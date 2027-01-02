// Spinor redistribution in the cluster and band Hamiltonian and overlap builders.
// A rank owns an entry of the small grid. Each of its two or four spin blocks
// has its own destination on the doubled grid, in the order 11, 22, 12, 21.
use super::{
    dcomplex, trans_indices_n_to_n2, CGlobals, MPI_Barrier, MPI_Comm, MPI_Comm_rank, MPI_Comm_size,
    MPI_Datatype, MPI_Isend, MPI_Recv, MPI_Wait,
};
use crate::native::{port_free_exchange, port_malloc, port_matrix};
use core::mem::{size_of, MaybeUninit};

pub(crate) enum Blocks {
    Cluster {
        real: [*mut f64; 3],
        imag: [*mut f64; 3],
    },
    Band([*mut dcomplex; 3]),
    RealOverlap(*mut f64),
    ComplexOverlap(*mut dcomplex),
}

impl Blocks {
    unsafe fn value(&self, block: usize, k: isize) -> (f64, f64) {
        let channel = block.min(2);
        let (r, i) = match self {
            Self::Cluster { real, imag } => (*real[channel].offset(k), *imag[channel].offset(k)),
            Self::Band(h) => {
                let z = *h[channel].offset(k);
                (z.r, z.i)
            }
            Self::RealOverlap(s) => (*s.offset(k), 0.0),
            Self::ComplexOverlap(s) => {
                let z = *s.offset(k);
                (z.r, z.i)
            }
        };
        (r, if block == 3 { -i } else { i })
    }
}

struct Round {
    comm: MPI_Comm,
    IDS: i32,
    IDR: i32,
    same_rank: bool,
}

impl Round {
    unsafe fn transfer<T: Copy>(
        &self,
        send: *mut T,
        size1: i32,
        recv: *mut T,
        size2: i32,
        datatype: MPI_Datatype,
    ) {
        if self.same_rank {
            for k in 0..size1 as isize {
                *recv.offset(k) = *send.offset(k);
            }
            return;
        }
        let tag = 999;
        let mut request = MaybeUninit::uninit();
        let mut stat = MaybeUninit::uninit();
        if size1 != 0 {
            MPI_Isend(
                send.cast(),
                size1,
                datatype,
                self.IDS,
                tag,
                self.comm,
                request.as_mut_ptr(),
            );
        }
        if size2 != 0 {
            MPI_Recv(
                recv.cast(),
                size2,
                datatype,
                self.IDR,
                tag,
                self.comm,
                stat.as_mut_ptr(),
            );
        }
        if size1 != 0 {
            MPI_Wait(request.as_mut_ptr(), stat.as_mut_ptr());
        }
    }
}

// Keep the order of the two scans and the tag order within each ring step.
// The alternate Hamiltonian writes just the received elements.
pub(crate) unsafe fn exchange(
    blocks: Blocks,
    output: *mut dcomplex,
    mpi_commWD: Option<MPI_Comm>,
    clear: bool,
) {
    let comm = mpi_commWD.unwrap_or_else(|| CGlobals::mpi_comm_level1);
    let (mut numprocs, mut myid) = (0, 0);
    MPI_Comm_size(comm, &mut numprocs);
    MPI_Comm_rank(comm, &mut myid);
    MPI_Barrier(comm);
    let integer = (&raw mut CGlobals::ompi_mpi_int).cast();
    let double = (&raw mut CGlobals::ompi_mpi_double).cast();
    let width = if matches!(blocks, Blocks::RealOverlap(_)) {
        1
    } else {
        2
    };
    let length = if matches!(blocks, Blocks::RealOverlap(_) | Blocks::ComplexOverlap(_)) {
        2
    } else {
        4
    };
    let Num_Snd = port_malloc(numprocs as usize * size_of::<i32>()).cast::<i32>();
    let Num_Rcv = port_malloc(numprocs as usize * size_of::<i32>()).cast::<i32>();
    let rounds = || {
        (0..numprocs).map(|ID| Round {
            comm,
            IDS: (myid + ID) % numprocs,
            IDR: (myid - ID + numprocs) % numprocs,
            same_rank: ID == 0,
        })
    };
    let scan = |visit: &mut dyn FnMut(usize, i32, i32, i32, isize, i32)| {
        for ID in 0..numprocs {
            *Num_Snd.offset(ID as isize) = 0;
        }
        for i1 in 0..CGlobals::na_rows {
            for j1 in 0..CGlobals::na_cols {
                let mut dest = [(0, 0, 0); 4];
                let [(id11, i11, j11), (id22, i22, j22), (id12, i12, j12), (id21, i21, j21)] =
                    &mut dest;
                trans_indices_n_to_n2(
                    myid, i1, j1, id11, i11, j11, id22, i22, j22, id12, i12, j12, id21, i21, j21,
                );
                for (block, &(ID, i2, j2)) in dest[..length].iter().enumerate() {
                    let count = Num_Snd.offset(ID as isize);
                    visit(
                        block,
                        ID,
                        i2,
                        j2,
                        (j1 * CGlobals::na_rows + i1) as isize,
                        *count,
                    );
                    *count += 1;
                }
            }
        }
    };
    scan(&mut |_, _, _, _, _, _| {});
    for step in rounds() {
        let mut size1 = *Num_Snd.offset(step.IDS as isize);
        let mut size2 = 0;
        step.transfer(&mut size1, 1, &mut size2, 1, integer);
        *Num_Rcv.offset(step.IDR as isize) = size2;
    }
    // The padded allocation can exceed an MPI int even when the message fits.
    let table = |counts: *mut i32, columns: i32| {
        move |ID: i32| (*counts.offset(ID as isize) as usize + 1) * columns as usize
    };
    let Snd_i2j2 = port_matrix::<i32>(numprocs, table(Num_Snd, 2));
    let Rcv_i2j2 = port_matrix::<i32>(numprocs, table(Num_Rcv, 2));
    let Snd_Hs = port_matrix::<f64>(numprocs, table(Num_Snd, width));
    let Rcv_Hs = port_matrix::<f64>(numprocs, table(Num_Rcv, width));
    scan(&mut |block, ID, i2, j2, source, k| {
        let index = (*Snd_i2j2.offset(ID as isize)).offset((2 * k) as isize);
        *index = i2;
        *index.add(1) = j2;
        let (r, i) = blocks.value(block, source);
        let dest = (*Snd_Hs.offset(ID as isize)).offset((width * k) as isize);
        *dest = r;
        if width == 2 {
            *dest.add(1) = i;
        }
    });
    for step in rounds() {
        let (s, r) = (step.IDS as isize, step.IDR as isize);
        let (ns, nr) = (*Num_Snd.offset(s), *Num_Rcv.offset(r));
        step.transfer(
            *Snd_i2j2.offset(s),
            2 * ns,
            *Rcv_i2j2.offset(r),
            2 * nr,
            integer,
        );
        step.transfer(
            *Snd_Hs.offset(s),
            width * ns,
            *Rcv_Hs.offset(r),
            width * nr,
            double,
        );
    }
    if clear {
        for k in 0..CGlobals::na_rows2 * CGlobals::na_cols2 {
            *output.offset(k as isize) = dcomplex { r: 0.0, i: 0.0 };
        }
    }
    for ID in 0..numprocs as isize {
        for k in 0..*Num_Rcv.offset(ID) {
            let index = (*Rcv_i2j2.offset(ID)).offset((2 * k) as isize);
            let (i2, j2) = (*index, *index.add(1));
            let value = (*Rcv_Hs.offset(ID)).offset((width * k) as isize);
            let dst = output.offset(((j2 - 1) * CGlobals::na_rows2 + (i2 - 1)) as isize);
            (*dst).r = *value;
            (*dst).i = if width == 2 { *value.add(1) } else { 0.0 };
        }
    }
    port_free_exchange(
        numprocs,
        [Num_Snd, Num_Rcv],
        [Snd_i2j2, Rcv_i2j2],
        [Snd_Hs, Rcv_Hs],
    );
}
