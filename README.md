# hace-cona-pcb

**Version**: 0.1.0  
**Edition**: 2021  
**License**: Proprietary  
**Description**: CONA PCB static dispatch backbone

---

## Overview

`hace-cona-pcb` (Printed Circuit Board) provides the static dispatch backbone for CONA. It implements hookpoint registration, kernel dispatch, and lifecycle management for FEM modules.

### Key Components

- **Hookpoint registry** — Static hookpoint registration and dispatch
- **Kernel** — Central dispatch kernel
- **Lifecycle** — Module lifecycle management
- **Pipeline** — Execution pipeline orchestration
- **Types** — Canonical PCB types

### Features

| Feature | Default | Description |
|---|---|---|
| `std` | ✅ | Standard library mode |

---

## Dependencies

- `blake3` 1.5.1

---

## Build

```bash
cd engine/hace/cona/pcb
cargo build --release
```

**END OF README**
