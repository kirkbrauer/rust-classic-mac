use rustc_abi::{CanonAbi, Reg, RegKind, Size, TyAbiInterface};

use crate::callconv::{ArgAbi, ComputeCallConv};

fn classify_ret<Ty>(ret: &mut ArgAbi<'_, Ty>) {
    if ret.layout.is_aggregate() {
        ret.make_indirect();
    } else {
        ret.extend_integer_width_to(32);
    }
}

fn classify_arg<'a, Ty, C>(cx: &C, arg: &mut ArgAbi<'a, Ty>)
where
    Ty: TyAbiInterface<'a, C> + Copy,
{
    if !arg.layout.is_sized() {
        // Not touching this...
        return;
    }
    if arg.layout.pass_indirectly_in_non_rustic_abis(cx) {
        arg.make_indirect();
        return;
    }
    if arg.layout.is_aggregate() {
        arg.pass_by_stack_offset(None);
    } else {
        arg.extend_integer_width_to(32);
    }
}

/// The Pascal convention of classic Mac OS, as clang (`__attribute__((pascal))`) has it: a
/// record of 1, 2 or 4 bytes is passed and returned as an integer of that size, a larger one by
/// address. A byte or a 16-bit value takes one 2-byte stack slot, so integers are not widened.
fn classify_pascal<Ty>(arg: &mut ArgAbi<'_, Ty>) {
    if !arg.layout.is_sized() {
        return;
    }
    if arg.layout.is_aggregate() {
        match arg.layout.size.bytes() {
            0 => {}
            size @ (1 | 2 | 4) => {
                arg.cast_to(Reg { kind: RegKind::Integer, size: Size::from_bytes(size) })
            }
            _ => arg.make_indirect(),
        }
    }
}

pub(crate) struct M64KCallConv {
    pascal: bool,
}

impl<'a, Ty, C> ComputeCallConv<'a, Ty, C> for M64KCallConv
where
    Ty: TyAbiInterface<'a, C> + Copy,
{
    fn new(_cx: &C, conv: CanonAbi, _c_variadic: bool) -> Self {
        Self { pascal: conv == CanonAbi::Pascal }
    }

    fn compute_ret_abi(&mut self, _cx: &C, ret: &mut ArgAbi<'a, Ty>) {
        if self.pascal {
            classify_pascal(ret);
        } else {
            classify_ret(ret);
        }
    }

    fn compute_arg_abi(&mut self, cx: &C, arg: &mut ArgAbi<'a, Ty>, _is_vararg: bool) {
        if self.pascal {
            classify_pascal(arg);
        } else {
            classify_arg(cx, arg);
        }
    }
}
