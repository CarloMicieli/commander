---
name: sqlx-sqlite
description: Persistence conventions for Commander with sqlx and SQLite - queries, migrations, transactions, mappers and database tests. Use when writing SQL, changing the schema, or implementing a repository.
---

# sqlx and SQLite

All of this belongs in `crates/libs/data`. No other crate depends on `sqlx`, except `crates/bin/app` where the wiring needs it.

## Queries

- Use the checked macros, `query!` and `query_as!`. Use `QueryBuilder` only when the shape of the query is dynamic.
- Always bind values. Never build SQL with `format!`.
- List the columns. Do not use `SELECT *`.
- The macros check against the database in `DATABASE_URL`, or against the `.sqlx/` folder when that is not set, as in CI. After changing a query or the schema:

  ```bash
  cargo sqlx prepare --workspace -- --all-targets
  ```

  Commit the updated `.sqlx/` with the change. The command needs `sqlx-cli`; ask the user before installing it.

## Migrations

- Never edit a migration that is on `main`: `sqlx` stores its checksum, and existing databases would refuse to start. Add a new one.
- Users have real data. A migration keeps it, or the user must agree to the loss first.
- SQLite supports few `ALTER TABLE` changes. For the others, create the new table, copy the rows, drop the old table, then rename. Check what happens to the foreign keys that point to it.
- Declare `NOT NULL`, `CHECK`, `UNIQUE` and foreign keys in the schema, and create `STRICT` tables. They are a second defence, not a replacement for domain validation.

## Connections

- Set options once, on `SqliteConnectOptions`: `foreign_keys(true)`, WAL journal mode and a `busy_timeout`. A pragma run on one pooled connection does not reach all the others.
- SQLite allows one writer at a time. Keep write transactions short, and never wait for the command station or the user inside one.
- Use a transaction when several writes must succeed together. If it reads before it writes, start it with `BEGIN IMMEDIATE`, because upgrading a read transaction can fail with `SQLITE_BUSY`.

## Mapping

- Rows are private types of this crate, named `Db<Entity>Row`. They never leave it.
- Convert them with a fallible `row_to_<entity>` function that uses the domain constructors. An invalid row is an error, not a default value.
- Map `sqlx::Error` to the error type of the repository trait. Translate a unique violation into its domain meaning, such as "address already in use".

## Tests

- Test repositories against a real SQLite database with all the migrations applied, never against a mock of `sqlx`.
- Use `#[sqlx::test]`, which gives each test its own database, and load the initial data from SQL fixtures instead of inserting it in the test:

  ```rust
  #[sqlx::test(
      migrations = "./migrations",
      fixtures("../../../fixtures/test_locomotives.sql")
  )]
  async fn it_should_report_an_unknown_locomotive(pool: sqlx::SqlitePool) {
  ```

  The path of `migrations` starts from the crate root, and the path of a fixture from the file that contains the test.
- With `sqlite::memory:`, limit the pool to one connection: each connection opens a separate empty database.
- Cover the round trip of an entity, each constraint that has a domain meaning, and the rollback of a failed transaction.
