// CPU occupation profiles, including the two optional source variants.
use super::{CGlobals, MPI_Allreduce, MPI_Isend, MPI_Recv, MPI_Request, MPI_Status, MPI_Wait};
use crate::native::{port_array, port_comm_info, port_counts, port_free, port_free_counts};
use core::ptr::null_mut;

const TAG: i32 = 999;
pub(super) const SPINOR: [(isize, isize); 4] = [(0, 0), (1, 1), (0, 1), (1, 0)];

#[derive(Clone, Copy)]
pub(crate) enum Profile {
    Standard,
    Dudarev,
    Diagnostic(unsafe fn(i32) -> !),
}

impl Profile {
    pub(crate) unsafe fn kind(self) -> i32 {
        match self {
            Self::Dudarev => 1,
            _ => CGlobals::Hub_Type,
        }
    }

    pub(crate) unsafe fn finish(self, kind: i32) {
        if let Self::Diagnostic(stop) = self {
            stop(kind);
        }
    }
}

unsafe fn spinor_field(s: isize, t: isize, mc: isize, i: isize, j: isize) -> *mut super::dcomplex {
    let matrix = *(*CGlobals::NC_v_eff.offset(s)).offset(t);
    (*(*matrix.offset(mc)).offset(i)).offset(j)
}

pub(crate) unsafe fn clear(mc: i32, i: i32, j: i32) {
    for (s, t) in SPINOR {
        let z = spinor_field(s, t, mc as isize, i as isize, j as isize);
        (*z).r = 0.0;
        (*z).i = 0.0;
    }
}

pub(crate) unsafe fn local_atom(index: i32) -> (i32, i32) {
    let global = *CGlobals::M2G.offset(index as isize);
    (global, *CGlobals::WhatSpecies.offset(global as isize))
}

pub(crate) unsafe fn now() -> f64 {
    let mut stamp = 0.0;
    crate::native::port_dtime(&mut stamp);
    stamp
}

// Print a trace with the label and field layout of its source declaration.
pub(super) unsafe fn write_sum(
    file: *mut super::FILE,
    label: &core::ffi::CStr,
    width: i32,
    precision: i32,
    sum: f64,
) {
    super::fprintf(
        file,
        c"%s = %*.*f\n".as_ptr(),
        label.as_ptr(),
        width,
        precision,
        sum,
    );
}

pub(crate) struct Exchange {
    size: i32,
    rank: i32,
    counts: [*mut i32; 2],
}

impl Exchange {
    pub(crate) unsafe fn new() -> Self {
        let (size, rank) = port_comm_info(CGlobals::mpi_comm_level1.cast());
        Self {
            size,
            rank,
            counts: port_counts(size),
        }
    }

    pub(crate) unsafe fn record_time(&self, atom: i32, start: f64) {
        let end = now();
        *CGlobals::time_per_atom.offset(atom as isize) += end - start;
    }

    pub(crate) unsafe fn collinear(self) {
        self.transfer(false);
    }

    pub(crate) unsafe fn spinors(self, terms: [f64; 3], ece: *mut f64) {
        for (i, mut term) in terms.into_iter().enumerate() {
            let mut sum = 0.0f64;
            MPI_Allreduce(
                (&raw mut term).cast(),
                (&raw mut sum).cast(),
                1,
                (&raw mut CGlobals::ompi_mpi_double).cast(),
                (&raw mut CGlobals::ompi_mpi_op_sum).cast(),
                CGlobals::mpi_comm_level1,
            );
            *ece.add(9 + i) = sum;
        }
        self.transfer(true);
    }

    // Complete all size messages before the second pass reuses the tag.
    unsafe fn transfer(self, nc: bool) {
        let comm = CGlobals::mpi_comm_level1;
        let [send, recv] = self.counts;
        let mut request: MPI_Request = null_mut();
        let mut status: MPI_Status = core::mem::zeroed();
        let int = (&raw mut CGlobals::ompi_mpi_int).cast();
        let double = (&raw mut CGlobals::ompi_mpi_double).cast();
        for data in [false, true] {
            for distance in 1..self.size {
                let dst = (self.rank + distance) % self.size;
                let src = (self.rank - distance + self.size) % self.size;
                let out = send.offset(dst as isize);
                let input = recv.offset(src as isize);
                let outgoing = *CGlobals::F_Snd_Num.offset(dst as isize);
                let incoming = *CGlobals::F_Rcv_Num.offset(src as isize);
                let mut payload = null_mut();
                if outgoing != 0 {
                    if data {
                        payload = port_array(*out as usize);
                        entries(dst, outgoing, nc, true, payload);
                        MPI_Isend(
                            payload.cast(),
                            *out,
                            double,
                            dst,
                            TAG,
                            comm,
                            &raw mut request,
                        );
                    } else {
                        let mut count = 0;
                        blocks(dst, outgoing, nc, true, |_, _, width| {
                            count += width * width
                        });
                        *out = if nc { 8 * count } else { count };
                        MPI_Isend(out.cast(), 1, int, dst, TAG, comm, &raw mut request);
                    }
                } else if !data {
                    *out = 0;
                }
                if incoming != 0 {
                    if data {
                        let received: *mut f64 = port_array(*input as usize);
                        MPI_Recv(
                            received.cast(),
                            *input,
                            double,
                            src,
                            TAG,
                            comm,
                            &raw mut status,
                        );
                        entries(src, incoming, nc, false, received);
                        port_free(received.cast());
                    } else {
                        MPI_Recv(input.cast(), 1, int, src, TAG, comm, &raw mut status);
                    }
                } else if !data {
                    *input = 0;
                }
                if outgoing != 0 {
                    MPI_Wait(&raw mut request, &raw mut status);
                    if data {
                        port_free(payload.cast());
                    }
                }
            }
        }
        port_free_counts(self.counts);
    }
}

unsafe fn blocks(
    rank: i32,
    count: i32,
    nc: bool,
    sending: bool,
    mut visit: impl FnMut(isize, isize, i32),
) {
    let peer = rank as isize;
    let last = if nc { 0 } else { CGlobals::SpinP_switch };
    for spin in 0..=last as isize {
        for n in 0..count as isize {
            use super::super::Set_XC_Grid::Port_xc_grid::indices;
            let (mc, gc) = if sending {
                let [mc, gc] = indices(peer, n, [CGlobals::Snd_MAN, CGlobals::Snd_GAN]);
                (mc as isize, gc as isize)
            } else {
                let [gc] = indices(peer, n, [CGlobals::Rcv_GAN]);
                (*CGlobals::F_TopMAN.offset(peer) as isize + n, gc as isize)
            };
            let species = *CGlobals::WhatSpecies.offset(gc);
            visit(spin, mc, *CGlobals::Spe_Total_NO.offset(species as isize));
        }
    }
}

// Visit the same scalar addresses on send and receive. Keep the four
// complex spin blocks in the original diagonal-first order at each point.
unsafe fn entries(rank: i32, count: i32, nc: bool, sending: bool, mut buffer: *mut f64) {
    let mut move_one = |value: *mut f64| {
        if sending {
            *buffer = *value;
        } else {
            *value = *buffer;
        }
        buffer = buffer.add(1);
    };
    blocks(rank, count, nc, sending, |spin, mc, width| {
        for i in 0..width as isize {
            for j in 0..width as isize {
                if nc {
                    for (s, t) in SPINOR {
                        let z = spinor_field(s, t, mc, i, j);
                        move_one(&raw mut (*z).r);
                        move_one(&raw mut (*z).i);
                    }
                } else {
                    let matrix = *CGlobals::v_eff.offset(spin);
                    move_one((*(*matrix.offset(mc)).offset(i)).offset(j));
                }
            }
        }
    });
}
