# Fluid Lab

**A GPU-accelerated fluid dynamics laboratory written in Rust.**

An experimental computational fluid dynamics (CFD) engine for exploring airflow,
aerodynamics, and eventually thermal simulations — from the wake behind a cylinder
to the airflow inside a computer case.

`Rust` · `wgpu` · `WGSL` · `Lattice Boltzmann Method`

> **Project status:** M0 is complete. On Apple M3 Pro the GPU computed integer
> squares and matched the CPU reference for up to one million elements. In M1,
> the CPU code initializes a D2Q9 grid at uniform density and velocity. The
> next step is to recover density and velocity from a cell's nine populations.

## Motivation

Fluid Lab is a hands-on exploration of GPU programming, numerical methods,
computer architecture, and high-performance computing.

The goal is to build a fluid solver from scratch, understand its underlying
physics, and investigate how memory layout, parallelism, and GPU architecture
affect performance — rather than simply integrating an existing CFD library.

## Vision

| Application | Goal |
| --- | --- |
| **Wind tunnel** | Explore airflow, pressure, and vortex formation around obstacles. |
| **Aerodynamics** | Investigate airfoils, angles of attack, lift, and drag. |
| **Thermal simulation** | Explore heat transfer, ventilation, and PC cooling. |

The initial focus is a small, validated **2D wind tunnel**. More complex
applications will follow only after the core solver is working.

## Technology stack

| Technology | Responsibility |
| --- | --- |
| Rust | Application logic, simulation core, CPU reference solver |
| wgpu | GPU resource management, compute pipelines, rendering |
| WGSL | Compute and graphics shaders |
| pollster | Blocking on asynchronous GPU initialization |
| bytemuck | Byte views of compatible Rust data for GPU buffers |
| winit | Window and event management (planned) |
| egui | Interactive controls and diagnostics (planned) |
| rayon / criterion | CPU parallelism and benchmarking (planned) |
| stl_io | STL geometry import (planned) |

The intended GPU backends are Metal on macOS and Vulkan or Direct3D 12 on Windows.

## Architecture

The following diagram represents the **target architecture**, not the current
implementation.

```mermaid
flowchart TD
    App["Application · Rust"] --> Engine["Simulation engine"]
    Engine --> CPU["CPU reference solver"]
    Engine --> GPU["GPU solver · wgpu"]
    GPU --> Compute["Compute shaders · WGSL"]
    Compute --> Buffers["GPU state buffers"]
    Buffers --> Renderer["Renderer · wgpu"]
    Renderer --> UI["Desktop interface · egui"]
    CPU -. "Verification" .-> GPU
```

### Simulation model

The initial solver will use the **Lattice Boltzmann Method (LBM)**:

- **D2Q9** lattice for two-dimensional flows.
- **BGK** collision operator.
- **Streaming** between neighboring lattice cells.
- **Bounce-back** boundary conditions for solid obstacles.
- Separate read and write buffers to avoid overwriting simulation state.

A later extension may introduce D3Q19 for three-dimensional flows and thermal
LBM for heat transfer.

## Development roadmap

### Phase 0 — GPU Playground

- [x] Discover a GPU adapter, log its name, and initialize a device and queue.
- [x] Allocate storage buffers and upload input data.
- [x] Execute a WGSL compute shader that copies an array.
- [x] Read the result back and verify it against the input array.
- [x] Compare GPU-computed squares with an independent CPU calculation.

### Phase 1 — CPU Reference Solver

- [x] Define the D2Q9 directions and weights and initialize a 2D lattice at equilibrium.
- [ ] Recover density and velocity from a cell's populations.
- [ ] Implement BGK collision and streaming.
- [ ] Verify mass and momentum conservation in a periodic domain.
- [ ] Implement wall boundaries and validate Poiseuille flow.
- [ ] Simulate flow around a cylinder and observe vortex shedding.

### Phase 2 — GPU Solver

- [ ] Port the solver to WGSL.
- [ ] Implement GPU ping-pong buffers and boundary conditions.
- [ ] Compare numerical results with the CPU reference solver.
- [ ] Benchmark throughput in MLUPS (million lattice updates per second).
- [ ] Investigate memory layout, workgroup sizes, and GPU readback overhead.

### Phase 3 — Interactive Wind Tunnel

- [ ] Visualize velocity, pressure, and vorticity.
- [ ] Add simulation controls and adjustable flow parameters.
- [ ] Support interactive obstacle placement.
- [ ] Display performance metrics.

**First release milestone:** a real-time 2D simulation of flow around a cylinder,
with visible vortex shedding and numerical checks against reference results.

### Future experiments

- [ ] Airfoils, angle of attack, lift and drag.
- [ ] 3D simulation using D3Q19.
- [ ] STL import and geometry voxelization.
- [ ] Thermal transport, fans, and computer enclosure cooling.

## Getting started

Prerequisites: Rust (stable), Cargo, and a compatible GPU with up-to-date drivers.

Once the initial Rust project has been initialized:

```bash
cargo run
```

The first experiment requires only:

```bash
cargo add wgpu pollster bytemuck
```

The expected initial source layout is intentionally small:

```text
fluid-lab/
├── Cargo.toml
├── README.md
├── DEVLOG.md
├── src/
│   ├── main.rs
│   └── gpu/
│       ├── mod.rs
│       └── context.rs
└── shaders/
    └── compute.wgsl
```

Add further modules when their responsibilities become clear.

## Research notes and validation

The project prioritizes understanding and reproducibility:

- Keep a CPU reference implementation before optimizing GPU kernels.
- Compare results against analytical solutions and established benchmarks.
- Check convergence as grid resolution changes.
- Measure end-to-end performance separately from kernel execution time.
- Record significant decisions, open questions, and the next experiment in
  `DEVLOG.md` so development can resume after a break.

Fluid Lab is an educational project, not a validated engineering CFD tool.
Visual plausibility alone does not establish physical accuracy.

## References

- [wgpu documentation](https://wgpu.rs/doc/wgpu/)
- [Learn Wgpu](https://sotrh.github.io/learn-wgpu/)
- [WGSL specification](https://www.w3.org/TR/WGSL/)
- [Introduction to LBM — Taylor–Green vortex decay](https://pycodegen.walberla.net/tutorial/lessons/taylorgreen/)
- [DFG cylinder flow benchmark — Re = 100](https://wwwold.mathematik.tu-dortmund.de/~featflow/en/benchmarks/cfdbenchmarking/flow/dfg_benchmark2_re100.html)

---

*Built as a research playground for understanding how physics, software, and hardware meet.*
