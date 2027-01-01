//! The repository of the equipment, against a real SQLite database.

use claims::{assert_err, assert_ok, assert_some};
use common::address::{AccessoryAddress, LocomotiveAddress};
use common::equipment::Equipment;
use common::id::{LocomotiveId, SignalId, TurnoutId};
use common::locomotive::{Locomotive, SymbolId};
use common::name::{LocomotiveName, SignalName, TurnoutName};
use common::repository::{EquipmentRepository as _, RepositoryError};
use common::signal::Signal;
use common::speed::SpeedLimit;
use common::turnout::{Polarity, Turnout};
use data::database::SqliteEquipmentRepository;
use pretty_assertions::assert_eq;
use sqlx::SqlitePool;
use std::{env, fs, process};

fn locomotive(id: u64, address: u16, cars: &[&str]) -> Locomotive {
    Locomotive {
        address: assert_ok!(LocomotiveAddress::new(address)),
        cars: cars.iter().map(|symbol| assert_ok!(SymbolId::new(symbol))).collect(),
        id: assert_ok!(LocomotiveId::new(id)),
        name: assert_ok!(LocomotiveName::new("E656 294")),
        symbol: assert_ok!(SymbolId::new("families/fs-e-656.electric-locomotive")),
        top_speed: assert_ok!(SpeedLimit::from_km_per_hour(150)),
    }
}

async fn load(pool: &SqlitePool) -> Equipment {
    assert_ok!(SqliteEquipmentRepository::new(pool.clone()).load().await)
}

#[sqlx::test(migrations = "./migrations", fixtures("fixtures/equipment.sql"))]
async fn it_should_read_the_equipment_in_order(pool: SqlitePool) {
    let equipment = load(&pool).await;

    let names: Vec<_> = equipment
        .locomotives()
        .iter()
        .map(|known| known.name.as_str())
        .collect();
    assert_eq!(vec!["Gr 740 009", "E464 231"], names);
    let cars: Vec<_> = equipment.locomotives()[1].cars.iter().map(SymbolId::as_str).collect();
    assert_eq!(
        vec!["families/fs-mdvc.open-coach", "families/fs-mdvc.driving-trailer"],
        cars
    );
    let turnout = assert_some!(equipment.turnout(assert_ok!(TurnoutId::new(31))));
    assert_eq!(Polarity::Inverted, turnout.polarity);
    assert_eq!(
        None,
        assert_some!(equipment.turnout(assert_ok!(TurnoutId::new(32)))).address
    );
    assert_eq!(1, equipment.signals().count());
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_read_back_what_it_saved(pool: SqlitePool) {
    let repository = SqliteEquipmentRepository::new(pool.clone());
    let locomotive = locomotive(common::id::MAX_ID, LocomotiveAddress::MAX, &["generic/gondola"]);
    let signal = Signal {
        address: Some(assert_ok!(AccessoryAddress::new(AccessoryAddress::MAX))),
        id: SignalId::random(),
        name: assert_ok!(SignalName::new("Protezione")),
        polarity: Polarity::Inverted,
    };
    let turnout = Turnout {
        address: None,
        id: TurnoutId::random(),
        name: assert_ok!(TurnoutName::new("Scambio 1")),
        polarity: Polarity::Normal,
    };

    assert_ok!(repository.save_locomotive(&locomotive).await);
    assert_ok!(repository.save_signal(&signal).await);
    assert_ok!(repository.save_turnout(&turnout).await);

    assert_eq!(Equipment::new([locomotive], [signal], [turnout]), load(&pool).await);
}

#[sqlx::test(migrations = "./migrations", fixtures("fixtures/equipment.sql"))]
async fn it_should_replace_the_equipment_with_the_same_identifier(pool: SqlitePool) {
    let repository = SqliteEquipmentRepository::new(pool.clone());
    let changed = locomotive(12, 740, &["generic/tank-cars"]);
    let mut turnout = assert_some!(load(&pool).await.turnout(assert_ok!(TurnoutId::new(32)))).clone();
    turnout.address = Some(assert_ok!(AccessoryAddress::new(2)));

    assert_ok!(repository.save_locomotive(&changed).await);
    assert_ok!(repository.save_turnout(&turnout).await);

    let equipment = load(&pool).await;
    // It keeps its place in the order.
    assert_eq!(changed, equipment.locomotives()[0]);
    assert_eq!(2, equipment.locomotives().len());
    assert_eq!(Some(&turnout), equipment.turnout(turnout.id));
}

#[sqlx::test(migrations = "./migrations", fixtures("fixtures/equipment.sql"))]
async fn it_should_refuse_the_address_of_another_locomotive(pool: SqlitePool) {
    let repository = SqliteEquipmentRepository::new(pool.clone());
    let before = load(&pool).await;

    let error = assert_err!(repository.save_locomotive(&locomotive(11, 3, &[])).await);

    assert!(matches!(error, RepositoryError::AddressInUse(address) if address.value() == 3));
    // The cars of the locomotive are still there too.
    assert_eq!(before, load(&pool).await);
}

#[sqlx::test(migrations = "./migrations", fixtures("fixtures/equipment.sql"))]
async fn it_should_remove_a_locomotive_with_its_cars(pool: SqlitePool) {
    let repository = SqliteEquipmentRepository::new(pool.clone());
    let id = assert_ok!(LocomotiveId::new(11));

    assert_ok!(repository.remove_locomotive(id).await);

    assert_eq!(None, load(&pool).await.locomotive(id));
    // The same identifier does not get the old cars back.
    assert_ok!(repository.save_locomotive(&locomotive(11, 464, &[])).await);
    assert!(assert_some!(load(&pool).await.locomotive(id)).cars.is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_report_a_row_that_is_not_valid(pool: SqlitePool) {
    assert_ok!(
        sqlx::query("INSERT INTO locomotives VALUES (1, 3, 'E464', 1, '../secret', 160)")
            .execute(&pool)
            .await
    );

    let result = SqliteEquipmentRepository::new(pool).load().await;

    assert!(matches!(result, Err(RepositoryError::Corrupt(_))), "{result:?}");
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_reject_addresses_out_of_range_in_the_schema(pool: SqlitePool) {
    for statement in [
        "INSERT INTO locomotives VALUES (1, 10240, 'E464', 1, 'generic/gondola', 160)",
        "INSERT INTO signals VALUES (1, 0, 'S', 'normal')",
        "INSERT INTO turnouts VALUES (1, 2045, 'T', 'normal')",
        "INSERT INTO turnouts VALUES (1, 1, 'T', 'sideways')",
    ] {
        assert_err!(sqlx::query(statement).execute(&pool).await, "{statement}");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_open_its_own_file_again(_pool: SqlitePool) {
    let folder = env::temp_dir().join(format!("commander-database-{}", process::id()));
    assert_ok!(fs::create_dir_all(&folder));
    let path = folder.join("commander.sqlite");
    let saved = locomotive(1, 3, &[]);

    let repository = assert_ok!(SqliteEquipmentRepository::open(&path).await);
    assert_ok!(repository.save_locomotive(&saved).await);
    repository.close().await;
    let repository = assert_ok!(SqliteEquipmentRepository::open(&path).await);
    let equipment = assert_ok!(repository.load().await);
    repository.close().await;

    assert_ok!(fs::remove_dir_all(&folder));
    assert_eq!([saved].as_slice(), equipment.locomotives());
}
