use crate::{DbIndex, InferFailReason, LuaInferCache, LuaType, LuaTypeDeclId, infer_expr};
use emmylua_parser::LuaCallExpr;

pub fn infer_define_class_call(
    db: &DbIndex,
    cache: &mut LuaInferCache,
    call_expr: LuaCallExpr,
) -> Result<LuaType, InferFailReason> {
    let arg_list = call_expr.get_args_list().ok_or(InferFailReason::None)?;
    let first_arg = arg_list.get_args().next().ok_or(InferFailReason::None)?;
    let class_name_expr = infer_expr(db, cache, first_arg)?;
    let class_name: String = match &class_name_expr {
        LuaType::StringConst(class_name) => class_name.as_ref().to_string(),
        _ => {
            return Err(InferFailReason::None);
        }
    };

    Ok(LuaType::Def(LuaTypeDeclId::global(&class_name)))
}
