# Commander documentation

- [Technical Architecture and Design](technical_design.md): the overall design, covering the technology stack, workspace organization, command stations, persistence, testing strategy and roadmap.
- [Implementation plan](implementation_plan.md): the steps to the first usable version, and what is left for later.
- [Addresses](addresses.md): how DCC addresses identify locomotive and accessory decoders, and how the command station tells them apart.
- [Command Channel](command_channel.md): how the application core sends commands to a command station driver through a Tokio channel.
- [Events](events.md): how driver events update the railway state and reach the layout on screen.
- [Turnouts](turnouts.md): how turnouts are modelled and controlled, including states, feedback, inversion, locking and persistence.
- [Railway Signalling](railway_signals.md): signalling terminology and the domain model for signals and their aspects, and how it stays independent of DCC.
- [Architecture Decision Records](adr/README.md): the significant decisions, with the status of each one and how to write a new record.
- [Releasing](releasing.md): how to publish a release, do a dry run and recover when something fails.
