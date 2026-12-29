//! Port of `source/filA3.py` (Hiori Kino, 2006): reads the output of
//! `/lib/cpp file.c` on standard input and reports pointer declarations,
//! `malloc`/`free` levels, possible `=+`/`=-` typos and pointers that are not
//! deallocated when their scope closes.
//!
//! The original is a Python 2 program. Every function keeps its original name
//! and local names; the module globals (`gindentlevel`, `glinenum`,
//! `gvariables`, `gthisfile`, `gthisline`) are fields of [`Port_module`]. A
//! `gvariables` element is the original 10-element list
//! `[indentlevel,kind,astlevel,name,blevel,y,glinenum,gthisfile,funcname,iarg]`,
//! held as a shared mutable entry so that `gvariables.index`/`remove`
//! (first structurally equal element) and the aliasing created by
//! `gvariables[i]=defst` behave as the Python lists do. The whole main loop
//! runs under the original bare `except:`; any raised error (including the
//! calls of the undefined `abort` and `_name`) ends it with the original
//! `_SERIOUS_ERROR_ aborted at` line and exit status 0.
#![allow(
    non_snake_case,
    non_camel_case_types,
    unused_variables,
    unused_assignments,
    clippy::ptr_arg,
    clippy::needless_range_loop
)]

use crate::Port_python2::{
    Port_Exc, Port_Int, Port_at, Port_index, Port_int, Port_join, Port_pad, Port_print,
    Port_readline, Port_remove, Port_repr_int, Port_repr_ints, Port_repr_list, Port_repr_str,
    Port_repr_strs,
};
use crate::Port_shell::{Port_Bytes, Port_isspace, Port_split};
use std::cell::RefCell;
use std::io::{BufRead, Write};
use std::rc::Rc;

/// One `gvariables` element (the original list built in `variables_add_a`).
#[derive(Clone, PartialEq)]
pub struct Port_entry {
    pub indentlevel: i64,
    pub kind: Port_Bytes,
    pub astlevel: i64,
    pub name: Port_Bytes,
    pub blevel: i64,
    pub y: Vec<i64>,
    pub glinenum: Port_Int,
    pub gthisfile: Port_Bytes,
    pub funcname: Port_Bytes,
    pub iarg: i64,
}

type Port_ref = Rc<RefCell<Port_entry>>;

impl Port_entry {
    /// `repr()` of the original list.
    fn Port_repr(&self) -> Port_Bytes {
        Port_repr_list([
            Port_repr_int(self.indentlevel),
            Port_repr_str(&self.kind),
            Port_repr_int(self.astlevel),
            Port_repr_str(&self.name),
            Port_repr_int(self.blevel),
            Port_repr_ints(&self.y),
            self.glinenum.Port_repr(),
            Port_repr_str(&self.gthisfile),
            Port_repr_str(&self.funcname),
            Port_repr_int(self.iarg),
        ])
    }
}

/// The original `mallocst`: `[]`, or `[[name,astlevel,blevel],[name,astlevel],[name,astlevel]]`.
type Port_mallocst = Option<((Port_Bytes, i64, i64), (Port_Bytes, i64), (Port_Bytes, i64))>;

/// The module globals of the original and its standard output.
pub struct Port_module<'a> {
    pub gindentlevel: i64,
    pub glinenum: Port_Int,
    pub gvariables: Vec<Port_ref>,
    pub gthisfile: Port_Bytes,
    pub gthisline: Port_Bytes,
    pub Port_out: Port_print<'a>,
}

//---------------------

pub fn variables_clear_at_level(Port_g: &mut Port_module, level: i64) -> Result<(), Port_Exc> {
    let _name_: &[u8] = b", in variables_clear_at_level";
    let mut rmlist: Vec<Port_ref> = Vec::new();
    for x in Port_g.gvariables.clone() {
        let Port_x = x.borrow().clone();
        if Port_x.indentlevel >= level {
            rmlist.push(x.clone());
            let pointer_level = Port_x.astlevel + Port_x.blevel;
            let alloc_level = &Port_x.y;
            let mut flag = 0;
            for i in 0..pointer_level {
                if *Port_at(alloc_level, i as usize)? != 0 {
                    flag = 1;
                }
            }
            if flag == 1 {
                let Port_text = Port_x.Port_repr();
                let Port_line = Port_g.glinenum;
                let Port_file = Port_g.gthisfile.clone();
                let Port_p = &mut Port_g.Port_out;
                if Port_x.indentlevel == 0 {
                    Port_p
                        .Port_s(b"_WARNING_")
                        .Port_s(&Port_file)
                        .Port_i(Port_line)
                        .Port_s(b"pointer is not deallocated")
                        .Port_o(&Port_text)
                        .Port_s(_name_)
                        .Port_nl();
                    Port_p.Port_nl();
                } else if Port_x.indentlevel.rem_euclid(10) == 0 {
                    Port_p
                        .Port_s(b"_ERROR_")
                        .Port_s(&Port_file)
                        .Port_i(Port_line)
                        .Port_s(b"some of pointer is not deallocated")
                        .Port_o(&Port_text)
                        .Port_s(_name_)
                        .Port_nl();
                    Port_p.Port_nl();
                } else {
                    Port_p
                        .Port_s(b"_WARNING_")
                        .Port_s(&Port_file)
                        .Port_i(Port_line)
                        .Port_s(b"pointer is passed to parent function")
                        .Port_o(&Port_text)
                        .Port_s(_name_)
                        .Port_nl();
                    Port_p.Port_nl();
                }
            }
        }
    }
    for x in rmlist {
        if Port_remove(&mut Port_g.gvariables, &x).is_err() {
            let Port_text = x.borrow().Port_repr();
            let Port_line = Port_g.glinenum;
            let Port_file = Port_g.gthisfile.clone();
            Port_g
                .Port_out
                .Port_s(b"_SERIOUS_ERROR_")
                .Port_s(&Port_file)
                .Port_i(Port_line)
                .Port_s(b"can not remove")
                .Port_o(&Port_text)
                .Port_s(_name_)
                .Port_nl();
            Port_g.Port_out.Port_nl();
        }
    }
    Ok(())
}

//-------------------

#[allow(clippy::too_many_arguments)]
pub fn variables_add_a(
    Port_g: &mut Port_module,
    indentlevel: i64,
    kind: &[u8],
    astlevel: i64,
    name: &[u8],
    blevel: i64,
    funcname: &[u8],
    iarg: i64,
) {
    let _name_: &[u8] = b", in variables_add_a";

    if name == b")" {
        return;
    }

    for x in Port_g.gvariables.clone() {
        if x.borrow().name == name {
            let Port_where = Port_index(&Port_g.gvariables, &x).unwrap_or_default();
            let Port_text = x.borrow().Port_repr();
            Port_g
                .Port_out
                .Port_s(b"_WARINIG_")
                .Port_s(b"another definition")
                .Port_s(name)
                .Port_n(Port_where as i64)
                .Port_o(&Port_text)
                .Port_s(_name_)
                .Port_nl();
        }
    }

    let mut y = Vec::new();
    for i in 0..astlevel + blevel {
        let _ = i;
        y.push(0);
    }
    let x = Port_entry {
        indentlevel,
        kind: kind.to_vec(),
        astlevel,
        name: name.to_vec(),
        blevel,
        y,
        glinenum: Port_g.glinenum,
        gthisfile: Port_g.gthisfile.clone(),
        funcname: funcname.to_vec(),
        iarg,
    };
    let Port_text = x.Port_repr();
    let Port_count = Port_g.gvariables.len() as i64;
    Port_g
        .Port_out
        .Port_s(b"variable definition ")
        .Port_o(&Port_text)
        .Port_n(Port_count)
        .Port_nl();
    Port_g.gvariables.push(Rc::new(RefCell::new(x)));
}

//------------------

pub fn process_function_definition(
    Port_g: &mut Port_module,
    s: &[Port_Bytes],
) -> Result<(), Port_Exc> {
    let _name_: &[u8] = b", in process_function_definition";
    if Port_at(s, 0)? == b"extern" {
        return Ok(());
    }

    if Port_g.gindentlevel != 10 {
        return Ok(());
    }

    Port_g
        .Port_out
        .Port_s(b"function=")
        .Port_o(&Port_repr_strs(s))
        .Port_nl();

    let mut ipos: i64 = -1;
    for i in 0..s.len() {
        if s[i] == b"(" {
            ipos = i as i64;
            break;
        }
    }
    if ipos < 0 {
        return Ok(());
    }

    let mut ast = 0;
    let mut r#type: Port_Bytes = Vec::new();
    let mut funcname: Port_Bytes = Vec::new();
    for i in 0..ipos as usize {
        if s[i] == b"static" {
            continue;
        } else if s[i] == b"*" {
            ast += 1;
        } else if r#type.is_empty() {
            r#type = s[i].clone();
        } else {
            funcname = s[i].clone();
        }
    }

    //	print "type,ast,funcname=",type,"-",ast,"-",funcname
    if !r#type.is_empty() && funcname.is_empty() {
        funcname = r#type;
        r#type = b"void".to_vec();
    }
    if r#type.is_empty() || funcname.is_empty() {
        let Port_line = Port_g.glinenum;
        let Port_file = Port_g.gthisfile.clone();
        Port_g
            .Port_out
            .Port_s(b"_SERIOUS_ERROR_")
            .Port_s(&Port_file)
            .Port_i(Port_line)
            .Port_s(b"error in process_function_definition 1")
            .Port_s(_name_)
            .Port_nl();
        Port_g.Port_out.Port_nl();
        // abort(0): the original calls an undefined name (NameError).
        return Err(Port_Exc::Port_NameError);
    }

    let mut arglist: Vec<Vec<Port_Bytes>> = Vec::new();
    let mut arg: Vec<Port_Bytes> = Vec::new();
    for i in 0..s.len() {
        if i as i64 <= ipos {
            continue;
        }
        if s[i] == b")" {
            continue;
        }
        if s[i] == b"{" {
            continue;
        }
        if s[i] == b"," && !arg.is_empty() {
            arglist.push(arg);
            arg = Vec::new();
            continue;
        }
        arg.push(s[i].clone());
    }
    if !arg.is_empty() {
        arglist.push(arg);
    }

    let Port_text = Port_repr_list(arglist.iter().map(|Port_arg| Port_repr_strs(Port_arg)));
    Port_g
        .Port_out
        .Port_s(b"arglist=")
        .Port_o(&Port_text)
        .Port_nl();

    let mut iarg = 0;
    for x in &arglist {
        let mut r#type: Port_Bytes = Vec::new();
        let mut name: Port_Bytes = Vec::new();
        let mut ast = 0;
        let mut blevel = 0;
        let mut blevel0 = 0;
        for y in x {
            if y == b"*" {
                ast += 1;
            }
            if y == b"[" {
                blevel += 1;
                blevel0 += 1;
            }
            if y == b"]" {
                blevel -= 1;
            } else if blevel == 0 {
                if r#type.is_empty() {
                    r#type = y.clone();
                } else {
                    name = y.clone();
                }
            }
        }
        if r#type == b"void" && name.is_empty() {
            continue;
        }
        if r#type.is_empty() || name.is_empty() {
            // print "_SERIOUS_ERROR","error in process_function_definition 2",_name
            // prints two items and then raises NameError on the undefined _name.
            Port_g
                .Port_out
                .Port_s(b"_SERIOUS_ERROR")
                .Port_s(b"error in process_function_definition 2");
            return Err(Port_Exc::Port_NameError);
        }
        let Port_level = Port_g.gindentlevel + 1;
        variables_add_a(
            Port_g, Port_level, &r#type, ast, &name, blevel0, &funcname, iarg,
        );
        iarg += 1;
    }
    let _ = ast;
    Ok(())
}

//------------------

pub fn process_analyze_eq(Port_g: &mut Port_module, s: &[Port_Bytes]) {
    let _name_: &[u8] = b", in process_analyze_eq";
    if s.len() == 1 {
        return;
    }
    for i in 0..s.len().saturating_sub(1) {
        for (Port_next, Port_message) in
            [(&b"+"[..], &b"possible += ?"[..]), (b"-", b"possible -= ?")]
        {
            if s[i] == b"=" && s[i + 1] == Port_next {
                let Port_line = Port_g.glinenum;
                let Port_file = Port_g.gthisfile.clone();
                let Port_this = Port_g.gthisline.clone();
                let Port_p = &mut Port_g.Port_out;
                Port_p.Port_o(&Port_repr_strs(s)).Port_nl();
                Port_p
                    .Port_s(&Port_file)
                    .Port_i(Port_line)
                    .Port_s(&Port_this)
                    .Port_nl();
                Port_p
                    .Port_s(b"_WARNING_")
                    .Port_s(&Port_file)
                    .Port_i(Port_line)
                    .Port_s(Port_message)
                    .Port_nl();
                Port_p.Port_nl();
            }
        }
    }
}

//-----------------------

pub fn process_vardef(Port_g: &mut Port_module, s: &mut Vec<Port_Bytes>) -> Result<i64, Port_Exc> {
    if Port_at(s, 0)? == b"if" {
        return Ok(1);
    }
    if s[0] == b"for" {
        return Ok(1);
    }
    if s[0] == b"else" {
        return Ok(1);
    }

    let mut i = 0;
    for x in s.iter() {
        if x == b"(" {
            i = 1;
        } else if x == b")" {
            if i == 1 {
                i = 2;
            }
        } else if x == b"{" && i == 2 {
            i = 3;
        }
    }
    if i == 3 {
        // this is a function definition, maybe
        process_function_definition(Port_g, s)?;
        return Ok(2);
    }

    i = 0;
    for x in s.iter() {
        if [&b"="[..], b"+", b"-", b"(", b"{", b"}", b"<", b">"].contains(&x.as_slice()) {
            i = 1;
        }
    }
    if i == 1 {
        return Ok(1);
    }

    let mut astlevel = 0;
    let mut blevel = 0;
    // lastkey=[] (an empty list; it later takes s[0] and is never read)
    let mut lastkey: Port_Bytes = Vec::new();

    if Port_at(s, 0)? == b"case" {
        return Ok(1);
    }
    if s[0] == b"typedef" {
        return Ok(1);
    }
    if s[0] == b"return" {
        return Ok(1);
    }
    if s[0] == b"static" {
        let x = s[0].clone();
        Port_remove(s, &x)?;
    }
    if Port_at(s, 0)? == b"extern" {
        let x = s[0].clone();
        Port_remove(s, &x)?;
    }

    for Port_word in [&b"struct"[..], b"unsigned"] {
        if Port_at(s, 0)? == Port_word {
            let mut Port_line: &[u8] = b"connect struct";
            if Port_word == b"unsigned" {
                Port_line = b"connect unsigned";
            }
            Port_g
                .Port_out
                .Port_s(Port_line)
                .Port_o(&Port_repr_strs(s))
                .Port_nl();
            let x1 = Port_at(s, 0)?.clone();
            let x2 = Port_at(s, 1)?.clone();
            Port_remove(s, &x1)?;
            Port_remove(s, &x2)?;
            let x12 = Port_join(&[x1, x2], b".");
            s.insert(0, x12);
        }
    }

    if s.len() <= 2 {
        return Ok(1);
    }
    i = 0;

    let mut kind: Port_Bytes = Vec::new();
    let mut name: Option<Port_Bytes> = None;
    for j in 0..s.len() {
        if j == 0 {
            kind = s[j].clone();
            lastkey = s[j].clone();
        }
        if s[j] == b"*" {
            astlevel += 1;
        } else if s[j] == b";" || s[j] == b"," {
            let Port_name = name.clone().ok_or(Port_Exc::Port_UnboundLocalError)?;
            let Port_level = Port_g.gindentlevel;
            variables_add_a(
                Port_g, Port_level, &kind, astlevel, &Port_name, blevel, b"", 0,
            );
            i = 2;
            astlevel = 0;
            blevel = 0;
        } else if s[j] == b"[" {
            blevel += 1;
        } else if s[j] == b"]" {
            let nothing = 0;
        } else if blevel == 0 {
            name = Some(s[j].clone());
        }
    }

    Ok(i)
}

//------------------------

pub fn malloc_check_pointerlevel_consistency(Port_g: &mut Port_module, s: &Port_mallocst) {
    let Some((_, s1, s2)) = s else {
        return;
    };
    let cast_pointer = s1.1;
    let sizeof_pointer = s2.1;
    if cast_pointer - 1 != sizeof_pointer {
        //	print gthisfile,glinenum,gthisline
        let Port_line = Port_g.glinenum;
        let Port_file = Port_g.gthisfile.clone();
        Port_g
            .Port_out
            .Port_s(b"_ERROR_")
            .Port_s(&Port_file)
            .Port_i(Port_line)
            .Port_s(b"cast_pointer-1 != sizeof_pointer")
            .Port_nl();
        Port_g.Port_out.Port_nl();
    }
}

//---------------------------

pub fn variables_find_defname(Port_g: &mut Port_module, name: &[u8]) -> Option<Port_ref> {
    let _name_: &[u8] = b", in variables_find_defname";
    let mut y: Option<Port_ref> = None;
    let mut ylist: Vec<Port_ref> = Vec::new();
    for x in &Port_g.gvariables {
        let gname = x.borrow().name.clone();
        if gname == name {
            y = Some(x.clone());
            ylist.push(x.clone());
        }
    }
    let Port_line = Port_g.glinenum;
    let Port_file = Port_g.gthisfile.clone();
    if ylist.len() > 1 {
        let Port_p = &mut Port_g.Port_out;
        Port_p
            .Port_s(b"_WARNING_")
            .Port_s(&Port_file)
            .Port_i(Port_line)
            .Port_s(b"more than 1 definition")
            .Port_s(name)
            .Port_nl();
        Port_p.Port_nl();
        for z in &ylist {
            let Port_text = z.borrow().Port_repr();
            Port_p.Port_o(&Port_text).Port_nl();
        }
    }
    if y.is_none() {
        Port_g
            .Port_out
            .Port_s(b"_ERROR_")
            .Port_s(&Port_file)
            .Port_i(Port_line)
            .Port_s(b"no definition")
            .Port_s(name)
            .Port_s(_name_)
            .Port_nl();
        Port_g.Port_out.Port_nl();
    }

    y
}

//----------------------------

pub fn malloc_check_var_consistency(
    Port_g: &mut Port_module,
    s: &Port_mallocst,
) -> Result<(), Port_Exc> {
    let _name_: &[u8] = b", in malloc_check_var_consistency";
    let Some((s0, s1, _)) = s else {
        return Ok(());
    };

    let varname = &s0.0;
    let Some(defst) = variables_find_defname(Port_g, varname) else {
        return Ok(());
    };
    let def_pointerlevel = defst.borrow().astlevel + defst.borrow().blevel;
    let var_pointerlevel = s0.1 + s0.2;
    let cast_pointerlevel = s1.1;
    //print "pointerlevel=",def_pointerlevel,var_pointerlevel,cast_pointerlevel
    let Port_line = Port_g.glinenum;
    let Port_file = Port_g.gthisfile.clone();
    if def_pointerlevel != var_pointerlevel + cast_pointerlevel {
        Port_g
            .Port_out
            .Port_s(b"_ERROR_")
            .Port_s(&Port_file)
            .Port_i(Port_line)
            .Port_s(b"ecast level")
            .Port_s(varname)
            .Port_s(_name_)
            .Port_nl();
        Port_g.Port_out.Port_nl();
    }

    // allocst=defst[5]: the entry's own list, so the assignment below is
    // visible through defst at once (it is written back immediately).
    let mut allocst = defst.borrow().y.clone();
    let Port_k = var_pointerlevel as usize;
    if *Port_at(&allocst, Port_k)? == 1 {
        Port_g
            .Port_out
            .Port_s(b"_ERROR_")
            .Port_s(&Port_file)
            .Port_i(Port_line)
            .Port_s(b"pointer is already allocated")
            .Port_s(varname)
            .Port_s(_name_)
            .Port_nl();
        Port_g.Port_out.Port_nl();
    }
    allocst[Port_k] = 1;
    defst.borrow_mut().y = allocst.clone();
    let i = Port_index(&Port_g.gvariables, &defst)?;
    // defst[5]=allocst (the same list)
    Port_g.gvariables[i] = defst;
    //print "new=",gvariables[i]
    Ok(())
}

//---------------------------------------

pub fn process_malloc(
    Port_g: &mut Port_module,
    s: &[Port_Bytes],
) -> Result<Port_mallocst, Port_Exc> {
    let mut mallocst: Port_mallocst = None;

    Port_g.Port_out.Port_o(&Port_repr_strs(s)).Port_nl();
    let mut blevel = 0;
    let mut astlevel = 0;
    let mut havex = 0;
    let mut name: Option<Port_Bytes> = None;
    for x in s {
        if x == b"[" {
            blevel += 1;
        } else if x == b"=" {
            havex = 1;
            break;
        } else if x == b"*" {
            astlevel += 1;
        } else if x == b"(" || x == b")" {
            let nothing = 0;
        } else if blevel == 0 {
            name = Some(x.clone());
        }
    }

    if havex == 0 {
        return Ok(mallocst);
    }

    let left = (
        name.ok_or(Port_Exc::Port_UnboundLocalError)?,
        astlevel,
        blevel,
    );
    //	print "left=",left

    astlevel = 0;
    let mut start = 0;
    let mut bstart = 0;
    let mut name: Port_Bytes = Vec::new();
    for x in s {
        if start == 0 {
            if x == b"=" {
                start = 1;
            }
        } else if start == 1 {
            if x == b"(" {
                bstart += 1;
            } else if x == b"*" {
                if bstart == 1 {
                    astlevel += 1;
                }
            } else if x == b")" {
                bstart -= 1;
                if !name.is_empty() && bstart == 0 {
                    break;
                }
            } else {
                name = x.clone();
            }
        }
    }
    //	print "cast=",[name,astlevel]

    let Port_cast = (name, astlevel);

    let mut mallocstart = 0;
    let mut sizeofstart = 0;
    blevel = 0;
    astlevel = 0;
    let mut name: Port_Bytes = Vec::new();
    for x in s {
        if x == b"malloc" {
            mallocstart = 1;
        }
        if mallocstart == 1 && x == b"sizeof" {
            sizeofstart = 1;
        }
        if mallocstart == 1 && sizeofstart == 1 {
            if x == b"(" {
                blevel += 1;
            } else if x == b")" {
                blevel -= 1;
                if blevel == 0 {
                    break;
                }
            } else if x == b"*" {
                astlevel += 1;
            } else {
                name = x.clone();
            }
        }
    }

    //	print "sizeof=",[name,astlevel]

    mallocst = Some((left, Port_cast, (name, astlevel)));
    Ok(mallocst)
}

//---------------------------------------
/// The original return value `[ast,name,blevel]`, or `[]`.
pub type Port_freest = Option<(i64, Port_Bytes, i64)>;

pub fn process_free(Port_g: &mut Port_module, s: &[Port_Bytes]) -> Result<Port_freest, Port_Exc> {
    let _name_: &[u8] = b", in process_free";
    Port_g
        .Port_out
        .Port_s(b"s=")
        .Port_o(&Port_repr_strs(s))
        .Port_nl();
    let mut start = 0;
    let mut bstart = 0;
    let mut ast = 0;
    let mut name: Port_Bytes = Vec::new();
    let mut blevel = 0;
    for x in s {
        if x == b"free" {
            start = 1;
        } else if x == b"(" && start == 1 {
            bstart = 1;
        }
        if bstart >= 1 {
            if x == b"*" {
                ast += 1;
            } else if x == b"[" {
                blevel += 1;
            } else if x == b"(" || x == b")" {
                let nothing = 0;
            } else if bstart == 1 {
                name = x.clone();
                bstart = 2;
            }
        }
    }

    //print 1,name,ast+blevel
    let mut status: Vec<i64> = Vec::new();
    let Some(x) = variables_find_defname(Port_g, &name) else {
        let Port_line = Port_g.glinenum;
        let Port_file = Port_g.gthisfile.clone();
        Port_g
            .Port_out
            .Port_s(b"_ERROR_")
            .Port_s(&Port_file)
            .Port_i(Port_line)
            .Port_s(b"no definition")
            .Port_s(&name)
            .Port_s(_name_)
            .Port_nl();
        Port_g.Port_out.Port_nl();
        return Ok(None);
    };

    //print "found",x
    // status=x[5]: the entry's own list, so its assignments are visible
    // through x at once (they are written back immediately).
    status = x.borrow().y.clone();
    let def_max_pointerlevel = x.borrow().astlevel + x.borrow().blevel;
    let Port_line = Port_g.glinenum;
    let Port_file = Port_g.gthisfile.clone();
    if def_max_pointerlevel <= ast + blevel {
        Port_g
            .Port_out
            .Port_s(b"_ERROR_")
            .Port_s(&Port_file)
            .Port_i(Port_line)
            .Port_s(b"more than pointer level")
            .Port_o(&Port_repr_strs(s))
            .Port_s(_name_)
            .Port_nl();
        Port_g.Port_out.Port_nl();
        return Ok(None);
    }
    let Port_k = (ast + blevel) as usize;
    let mut y: Option<Port_ref> = None;
    if status[Port_k] == 1 {
        status[Port_k] = 0;
        x.borrow_mut().y = status.clone();
        y = Some(x.clone());
    } else if status[Port_k] == 0 {
        Port_g
            .Port_out
            .Port_s(b"_ERROR_")
            .Port_s(&Port_file)
            .Port_i(Port_line)
            .Port_s(b"already deallocated")
            .Port_o(&Port_repr_strs(s))
            .Port_s(_name_)
            .Port_nl();
        Port_g.Port_out.Port_nl();
        y = Some(x.clone());
    }
    //print "status=",status

    if !status.is_empty() {
        //	print status
        let i = Port_index(&Port_g.gvariables, &x)?;
        // y[5]=status (the same list); y is unbound if status held another value
        let y = y.ok_or(Port_Exc::Port_UnboundLocalError)?;
        Port_g.gvariables[i] = y;
        //print "new status=",gvariables[i]
    }

    Ok(Some((ast, name, blevel)))
}

//-----------------------------------------------

pub fn processIt(Port_g: &mut Port_module, s: &mut Vec<Port_Bytes>) -> Result<(), Port_Exc> {
    process_analyze_eq(Port_g, s);

    let i = process_vardef(Port_g, s)?;

    // i=2 is variable definition
    if i == 2 {
        return Ok(());
    }

    for x in s.clone() {
        if x == b"malloc" {
            //		print "malloc"
            let Port_line = Port_g.glinenum;
            let Port_file = Port_g.gthisfile.clone();
            let Port_this = Port_g.gthisline.clone();
            Port_g
                .Port_out
                .Port_s(&Port_file)
                .Port_i(Port_line)
                .Port_s(&Port_this)
                .Port_nl();
            let mallocst = process_malloc(Port_g, s)?;
            malloc_check_pointerlevel_consistency(Port_g, &mallocst);
            malloc_check_var_consistency(Port_g, &mallocst)?;
        } else if x == b"free" {
            //		print "free"
            let Port_line = Port_g.glinenum;
            let Port_file = Port_g.gthisfile.clone();
            let Port_this = Port_g.gthisline.clone();
            Port_g
                .Port_out
                .Port_s(&Port_file)
                .Port_i(Port_line)
                .Port_s(&Port_this)
                .Port_nl();
            let freest = process_free(Port_g, s)?;
        }
    }
    Ok(())
}

//---------------------------------------------------------------
//           main
//---------------------------------------------------------------

fn Port_try(Port_g: &mut Port_module, Port_in: &mut dyn BufRead) -> Result<(), Port_Exc> {
    Port_g.gindentlevel = 0;
    Port_g.glinenum = Port_Int::Port_small(0);
    Port_g.gvariables = Vec::new();
    let mut x: Vec<Port_Bytes> = Vec::new();
    let mut stringmode = 0;
    Port_g.gthisfile = Vec::new();
    let mut sm: Vec<Port_Bytes> = Vec::new();
    loop {
        let s = Port_readline(Port_in);
        Port_g.gthisline = s
            .iter()
            .copied()
            .filter(|&Port_c| Port_c != b'\n')
            .collect();
        if s.is_empty() {
            let Port_line = Port_g.glinenum;
            let Port_file = Port_g.gthisfile.clone();
            let Port_count = Port_g.gvariables.len() as i64;
            Port_g
                .Port_out
                .Port_s(b"leave")
                .Port_n(0)
                .Port_s(b"at")
                .Port_i(Port_line)
                .Port_s(&Port_file)
                .Port_n(Port_count)
                .Port_nl();
            variables_clear_at_level(Port_g, 0)?;
            let Port_file = Port_g.gthisfile.clone();
            Port_g
                .Port_out
                .Port_s(b"File")
                .Port_s(&Port_file)
                .Port_s(b": processed successfully")
                .Port_nl();
            break;
        }
        Port_g.glinenum = Port_g.glinenum.Port_add(1);
        //print "linenum=",glinenum,s
        if s[0] == b'#' {
            let s1 = Port_split(&s, Port_isspace);
            //glinenum=string.atoi(s1[1])-1
            Port_g.glinenum = Port_int(Port_at(&s1, 1)?)?.Port_add(-1);
            Port_g.gthisfile = Port_at(&s1, 2)?.clone();
            //print "linenum,file=",glinenum,gthisfile
            continue;
        }
        let s = Port_pad(&s);

        let s1 = Port_split(&s, Port_isspace);

        //exception
        if s1.len() > 6 && s1[0] == b"extern" && s1[1] == b"void" {
            // extern void free ( ... ) ;
            continue;
        }

        for y in &s1 {
            if y[0] == b'"' && stringmode == 0 {
                stringmode = 1;
            }
            if stringmode == 1 {
                sm = vec![y.clone()];
                if y.len() > 1 && y[y.len() - 1] == b'"' {
                    stringmode = 0;
                    x.push(y.clone());
                    sm = Vec::new();
                } else {
                    stringmode = 2;
                }
            } else if stringmode == 2 {
                sm.push(y.clone());
                if y[y.len() - 1] == b'"' {
                    stringmode = 0;
                    let smj = Port_join(&sm, b" ");
                    x.push(smj);
                }
            } else {
                x.push(y.clone());
                if y == b";" {
                    processIt(Port_g, &mut x)?;
                    x = Vec::new();
                } else if y == b"{" {
                    Port_g.gindentlevel += 10;
                    //print "enter",gindentlevel,"at",glinenum,gthisfile,len(gvariables)
                    processIt(Port_g, &mut x)?;
                    x = Vec::new();
                } else if y == b"}" {
                    processIt(Port_g, &mut x)?;
                    //print "leave",gindentlevel,"at",glinenum,gthisfile,len(gvariables)
                    let Port_level = Port_g.gindentlevel;
                    variables_clear_at_level(Port_g, Port_level)?;
                    x = Vec::new();
                    Port_g.gindentlevel -= 10;
                }
            }
        }
    }
    Ok(())
}

/// The original program reading `Port_in` and printing to `Port_w`
/// (`/lib/cpp file.c | python filA3.py`); the exit status is always 0.
pub fn Port_run(Port_in: &mut dyn BufRead, Port_w: &mut dyn Write) -> i32 {
    let mut Port_g = Port_module {
        gindentlevel: 0,
        glinenum: Port_Int::Port_small(0),
        gvariables: Vec::new(),
        gthisfile: Vec::new(),
        gthisline: Vec::new(),
        Port_out: Port_print {
            Port_w,
            Port_softspace: false,
        },
    };
    if Port_try(&mut Port_g, Port_in).is_err() {
        let _name_: &[u8] = b", in main";
        let Port_line = Port_g.glinenum;
        let Port_file = Port_g.gthisfile.clone();
        Port_g
            .Port_out
            .Port_s(b"_SERIOUS_ERROR_ aborted at")
            .Port_i(Port_line)
            .Port_s(&Port_file)
            .Port_s(_name_)
            .Port_nl();
    }
    0
}

/// `python filA3.py` on standard input and output.
pub fn Port_main() -> i32 {
    crate::Port_python2::Port_python_main(Port_run)
}
