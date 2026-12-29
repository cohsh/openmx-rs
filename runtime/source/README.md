# Numerical library

The `openmx-source` crate contains the translated program modules, numerical routines and bundled eigenvalue solvers. [The root build instructions](../../BUILD.md) describe the supported platform and optional interfaces.

The main program uses the original initialization sequence and global state. Direct calls require the original memory, aliasing, initialization and parallel execution contracts. The library exposes unsafe interfaces. An unsupported path can terminate the process. [port_boundary.rs](port_boundary.rs) implements the common boundary for unsupported operations.

The optional test probes expose selected internal routines to external comparison drivers. The default build does not enable these probes.
