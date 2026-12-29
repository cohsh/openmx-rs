// Original source: source/example_openmx_api.py, T. Ozaki, 15 April 2026.
//! Split MPI.COMM_WORLD with mpi4py and call the Python OpenMX API.
use crate::Port_Python::Port_embed::{
    Port_from, Port_import, Port_int, Port_interpreter, Port_result, Port_str, Port_system_exit,
    Py_EQ, Py_GT,
};
use core::ffi::{c_char, c_int, CStr};

const PORT_API: &CStr = c"pyopenmx_api";

unsafe fn Port_body() -> Port_result<()> {
    let Port_globals = Port_import(c"__main__")?;
    let MPI = Port_globals.Port_bind(c"MPI", Port_from(c"mpi4py", c"MPI")?)?;
    let pyopenmx_api = Port_globals.Port_bind(PORT_API, Port_import(PORT_API)?)?;

    let comm = Port_globals.Port_bind(c"comm", MPI.Port_attr(c"COMM_WORLD")?)?;
    let world_rank =
        Port_globals.Port_bind(c"world_rank", comm.Port_attr(c"Get_rank")?.Port_call([])?)?;
    let world_size =
        Port_globals.Port_bind(c"world_size", comm.Port_attr(c"Get_size")?.Port_call([])?)?;

    let nsplit = Port_globals.Port_bind(c"nsplit", Port_int(2)?)?;
    let nth = Port_globals.Port_bind(c"nth", Port_int(1)?)?;

    let print = Port_import(c"builtins")?.Port_attr(c"print")?;
    if nsplit.Port_compare(Py_GT, &world_size)? {
        if world_rank.Port_compare(Py_EQ, &Port_int(0)?)? {
            print.Port_call([&Port_str(c"Error: nsplit is larger than world_size")?])?;
        }
        return Port_system_exit(1);
    }

    let color = Port_globals.Port_bind(
        c"color",
        world_rank
            .Port_multiply(&nsplit)?
            .Port_floor_divide(&world_size)?,
    )?;
    let subcomm = Port_globals.Port_bind(
        c"subcomm",
        comm.Port_attr(c"Split")?.Port_call([&color, &world_rank])?,
    )?;

    let input_file = Port_globals.Port_bind(
        c"input_file",
        if color.Port_compare(Py_EQ, &Port_int(0)?)? {
            Port_str(c"./Methane.dat")?
        } else {
            Port_str(c"./Cdia.dat")?
        },
    )?;

    print.Port_call([
        &Port_str(c"before run:")?,
        &Port_str(c"world_rank =")?,
        &world_rank,
        &Port_str(c"world_size =")?,
        &world_size,
        &Port_str(c"color =")?,
        &color,
        &Port_str(c"sub_rank =")?,
        &subcomm.Port_attr(c"Get_rank")?.Port_call([])?,
        &Port_str(c"sub_size =")?,
        &subcomm.Port_attr(c"Get_size")?.Port_call([])?,
        &Port_str(c"input =")?,
        &input_file,
    ])?;

    let ierr = Port_globals.Port_bind(
        c"ierr",
        pyopenmx_api.Port_attr(c"run")?.Port_call([
            &subcomm.Port_attr(c"py2f")?.Port_call([])?,
            &input_file,
            &nth,
        ])?,
    )?;

    print.Port_call([
        &Port_str(c"after run:")?,
        &Port_str(c"world_rank =")?,
        &world_rank,
        &Port_str(c"color =")?,
        &color,
        &Port_str(c"ierr =")?,
        &ierr,
    ])?;
    Ok(())
}

/// # Safety
/// Call once with a valid process argv, before Python or MPI starts. The
/// interpreter and mpi4py own initialization and shutdown on this thread.
/// The input and MPI configuration must satisfy the OpenMX API contract.
pub unsafe fn Port_main(Port_argc: c_int, Port_argv: *mut *mut c_char) -> c_int {
    Port_interpreter(
        Port_argc,
        Port_argv,
        PORT_API,
        crate::pyopenmx_api::PyInit_pyopenmx_api,
        Port_body,
    )
}
