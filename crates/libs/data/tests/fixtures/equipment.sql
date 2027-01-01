INSERT INTO locomotives (id, address, name, position, symbol, top_speed)
VALUES (11, 464, 'E464 231', 2, 'prototypes/fs-e464', 160),
       (12, 3, 'Gr 740 009', 1, 'prototypes/fs-gr740', 65);

INSERT INTO locomotive_cars (locomotive_id, position, symbol)
VALUES (11, 1, 'families/fs-mdvc.driving-trailer'),
       (11, 0, 'families/fs-mdvc.open-coach');

INSERT INTO signals (id, address, name, polarity)
VALUES (21, 100, 'S1', 'normal');

INSERT INTO turnouts (id, address, name, polarity)
VALUES (31, 1, 'T1', 'inverted'),
       (32, NULL, 'T2', 'normal');
