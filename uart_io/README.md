# UART I/O (ST-Link VCP)

A simple UART echo demo using the STM32F469I-Discovery on-board ST-Link virtual COM port (VCP).

## Overview

- Prints a startup banner over UART
- Echoes every received character
- Displays a `uart>` prompt after each line

## UART Pins

This demo uses **USART6**:

| Function | GPIO | Pin | AF |
|----------|------|-----|----|
| TX       | GPIOG | PG14 | AF8 |
| RX       | GPIOG | PG9  | AF8 |

## Build

```bash
cd uart_io
cargo build --release
```

## Flash

```bash
arm-none-eabi-objcopy -O binary ./target/thumbv7em-none-eabihf/release/uart_io ./target/thumbv7em-none-eabihf/release/uart_io.bin
st-flash write ./target/thumbv7em-none-eabihf/release/uart_io.bin 0x08000000
```

## Serial Terminal

- **Baud:** 115200
- **Format:** 8N1

Example (Windows):

```
putty -> Serial @ 115200
```

Example (Linux/macOS):

```
minicom -D /dev/ttyUSB0 -b 115200
```

## Notes

- If you are using WSL2, follow the usbipd-win steps in the repo root README.
