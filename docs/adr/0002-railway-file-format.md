# 0002. The `.railway` layout file

- **Status**: Proposed
- **Date**: 2027-01-01

## Context

Users export a layout to a file, and import it on another computer. [Technical Architecture and Design](../technical_design.md#64-layout-sharing) started from plain JSON and kept the `.railway` extension for a later archive with custom graphics. The project owner asked for a compressed JSON file with the `.railway` extension, a schema to validate it, and a version that points to the schema.

## Decision drivers

- A wrong or damaged file is refused with a clear reason, and never changes the current layout
- Files written today can still be read when the format changes
- Other programs can read and check the files
- No configuration of locomotives or decoders in the file

## Considered options

### Option 1: one JSON document, compressed with Zstandard

- Good, because any JSON tool can read it after `zstd -d`.
- Good, because Zstandard is the compression named in the technology stack.
- Bad, because there is no place for images. They would need a new version of the format.

### Option 2: a ZIP archive with a manifest, the layout and the assets

- Good, because custom symbols can travel with the layout.
- Bad, because custom symbols do not exist yet, and an archive needs more rules and more checks, such as on the paths of its entries.

## Decision

Option 1.

- The file is one Zstandard frame that contains one UTF-8 JSON document.
- `version` is an integer, and the only field that every version has. Version `1` is described by [`assets/schemas/railway-v1.schema.json`](../../assets/schemas/railway-v1.schema.json), a JSON Schema (draft 2020-12). `$schema` repeats the address of the schema for editors and other programs. Commander ignores it, and never downloads a schema.
- A file is read in four steps, and each one has its own error: decompress, read `version`, validate against the schema of that version, and build the layout with the rules that a schema cannot express, such as two tracks on one tile.
- The size after decompression is limited to 16 MiB, so that a small hostile file cannot fill the memory.
- A change that an older Commander cannot read needs a new version and a new schema. A published schema only changes to correct it.
- Connections between tracks are not stored. They follow from the kind, the position and the rotation of the pieces, so that the file cannot contradict itself.
- Turnouts and signals are references. Their names and addresses stay in SQLite. An import reports the references that this computer does not know.
- References are random numbers up to 2^53 - 1, which JSON keeps exactly. Counting from 1 would connect an imported turnout to an unrelated one on another computer.

## Consequences

- **Positive**: small files, with one documented structure that is checked before use.
- **Negative**: after an import on another computer, the addresses must be entered again.
- **Neutral**: if custom graphics arrive, a later version can become an archive. The first bytes of the file tell the two apart.

## More information

- [JSON Schema](https://json-schema.org/draft/2020-12)
- [Zstandard format, RFC 8878](https://www.rfc-editor.org/rfc/rfc8878)
