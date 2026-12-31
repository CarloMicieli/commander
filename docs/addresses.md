# Addresses

In **DCC (Digital Command Control)**, addresses are used to identify individual decoders on the railway layout. However, **locomotives (rolling stock) and accessories do not necessarily share the same address space in practical terms**.

The distinction is important because DCC defines different types of decoder addresses and commands.

## 1. Locomotive addresses (mobile decoders)

Each locomotive equipped with a DCC decoder has an address.

There are two address formats:

| Address type | Range | Description |
|---|---:|---|
| Short address | 1–127 | Usually used for basic locomotive addressing |
| Long address | 128–10239 | Extended addressing for more locomotives |

DCC also allows long addresses below 128, and a decoder with long address 3 is not the same as one with short address 3. Commander does not support them: it treats every address up to 127 as short.

Address 0 is reserved for analogue operation in certain DCC contexts.

A command station uses the locomotive address to send commands such as:
- Speed and direction.
- Lighting.
- Sound functions.
- Other decoder functions (F0–F28 and beyond, depending on decoder capabilities).

## 2. Accessory addresses (stationary decoders)

Accessories use addresses to control stationary devices, such as:
- Turnouts (points).
- Signals.
- Level-crossing controls.
- Lighting.
- Other layout automation devices.

For basic DCC accessory decoders, the NMRA convention provides accessory decoder addresses from **1 to 2044**.

An accessory decoder address can identify multiple outputs (typically four pairs of outputs, depending on decoder implementation).

For example:

| Accessory address | Example application |
|---|---|
| 1 | Turnout 1 |
| 2 | Turnout 2 |
| 3 | Signal 1 |
| 4 | Signal 2 |

## 3. Do locomotives and accessories share the same address range?

**No, they are logically separate address spaces.**

Although the numerical values can overlap, a locomotive address and an accessory address identify different devices.

For example:

| Device | Address | Meaning |
|---|---:|---|
| Locomotive A | 3 | Control locomotive A |
| Locomotive B | 100 | Control locomotive B |
| Turnout 1 | 3 | Operate turnout 1 |
| Signal 1 | 100 | Control signal 1 |

There is no conflict between locomotive address 3 and accessory address 3.

This is because DCC uses different packet formats and instructions for mobile decoders and accessory decoders.

## 4. How does the command station distinguish them?

The DCC command station generates packets on the same physical track bus, but the packets contain different instruction types.

Conceptually:

- **Mobile decoder packet:** Address + locomotive command (speed, direction, functions).
- **Accessory decoder packet:** Accessory address + accessory command (activate/deactivate output).

The decoder interprets the packet type and checks whether the address applies to it.

Therefore, the same physical DCC bus can control locomotives and accessories simultaneously.

## 5. Practical address management

For a well-organised layout, separate logical address ranges are recommended, even though DCC does not require this.

For example:

| Address range | Application |
|---|---|
| 1–127 | Locomotives (short addresses) |
| 128–999 | Locomotives (long addresses) |
| 1–500 | Turnouts and other accessories |
| 501–1000 | Signals |
| 1001–2044 | Other stationary accessories |

These are organisational conventions, not technical DCC restrictions.

---

### 6. Important distinction: DCC address vs. decoder address

There is another detail worth understanding.

An accessory decoder may have:
- A decoder address (identifying the decoder).
- Multiple output addresses (identifying individual accessory functions).

For example, one accessory decoder might control four turnouts. Depending on the decoder architecture and addressing convention, these can occupy four consecutive accessory addresses.

This is particularly relevant when designing a layout with many accessories.

**Bottom line:** DCC uses a common physical communication bus but separate logical address spaces for mobile and accessory decoders. Therefore, locomotive address 3 and turnout address 3 can coexist without any conflict.
