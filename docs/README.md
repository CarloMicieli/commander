# Commander documentation

- [TECHNICAL_DESIGN](technical_design.md): the overall architecture, covering the technology stack, workspace organization, command stations, persistence, testing strategy and roadmap.
- [ADDRESSES](addresses.md): how DCC addresses identify locomotive and accessory decoders, and how the command station tells them apart.
- [COMMAND_CHANNEL](command_channel.md): how the application core sends commands to a command station driver through a Tokio channel.
- [EVENTS](events.md): how driver events update the railway state and reach the layout on screen.
- [TURNOUTS](turnouts.md): how turnouts are modelled and controlled, including states, feedback, inversion, locking and persistence.
- [RAILWAY_SIGNALS](railway_signals.md): signalling terminology and the domain model for signals, their aspects and their DCC outputs.
