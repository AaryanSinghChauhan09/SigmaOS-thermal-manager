# SigmaOS-thermal-manager

Thermal management and fan control for SigmaOS.

## Features

- **Thermal Zones**: Multiple thermal zones with temperature monitoring
- **Fan Control**: Fan management with Auto/Fixed/Max modes
- **Fan Curves**: Custom fan curves with temperature-speed points
- **Thresholds**: Critical, passive, and active cooling temperatures
- **Cooling Devices**: Fan, pump, liquid cooler support
- **JSON Persistence**: `$XDG_STATE_HOME/sigmaos/thermal-manager.json`

## CLI

```
sigmaos-thermal-manager add-zone <id> <name> <critical>
sigmaos-thermal-manager add-fan <id> <name> <zone>
sigmaos-thermal-manager list-zones
sigmaos-thermal-manager list-fans
sigmaos-thermal-manager set-fan-mode <id> <mode>
sigmaos-thermal-manager update-temp <zone> <temp>
sigmaos-thermal-manager path
```

## Build & Test

```sh
cargo build
cargo test
```

## See Also

- [SigmaOS-sensor-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-sensor-manager) — Hardware sensor monitoring
- [SigmaOS-upower](https://github.com/AaryanSinghChauhan09/SigmaOS-upower) — Power management daemon for SigmaOS — battery, power source, and device power monitoring
- [SigmaOS-fan-control](https://github.com/AaryanSinghChauhan09/SigmaOS-fan-control) — real fan control via hwmon sysfs
