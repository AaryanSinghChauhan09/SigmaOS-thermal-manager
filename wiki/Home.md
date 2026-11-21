# SigmaOS-thermal-manager

SigmaOS integration component for **TLP power/thermal**.

## Commands

```bash
sigmaos-thermal-manager install   # install package + deploy defaults
sigmaos-thermal-manager deploy    # copy config templates to $HOME
sigmaos-thermal-manager status    # binary/package/config report
sigmaos-thermal-manager reset     # remove deployed config
sigmaos-thermal-manager open      # launch the application
```

## Design

- Shell-based component manager (Omarchy-style per-app repos)
- Secure defaults; no secrets stored
- Deterministic `test.sh` with isolated `$HOME`
