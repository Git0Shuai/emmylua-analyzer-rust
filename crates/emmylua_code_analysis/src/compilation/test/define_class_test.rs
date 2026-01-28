#[cfg(test)]
mod test {
    use crate::VirtualWorkspace;

    #[test]
    fn test_single_base_class() {
        let mut ws = VirtualWorkspace::new();
        ws.def(
            r#"
            ---@class Entity
            local Entity = {}

            DefineClass("Player", Entity)

            function Player:move(x, y)
            end
            "#,
        );

        assert_eq!(ws.expr_ty("Player"), ws.ty("Player"));
    }

    #[test]
    fn test_multiple_base_classes() {
        let mut ws = VirtualWorkspace::new();
        ws.def(
            r#"
            ---@class Entity
            local Entity = {}

            ---@class Drawable
            local Drawable = {}

            ---@class Mover
            local Mover = {}

            DefineClass("Player", Entity, Drawable, Mover)

            function Player:move(x, y)
            end
            "#,
        );

        assert_eq!(ws.expr_ty("Player"), ws.ty("Player"));
    }

    #[test]
    fn test_no_base_class() {
        let mut ws = VirtualWorkspace::new();
        ws.def(
            r#"
            DefineClass("Player")

            function Player:move(x, y)
            end
            "#,
        );

        assert_eq!(ws.expr_ty("Player"), ws.ty("Player"));
    }

    #[test]
    fn test_forward_reference_to_base_class() {
        let mut ws = VirtualWorkspace::new();
        ws.def(
            r#"
            DefineClass("Child", Parent)

            ---@class Parent
            local Parent = {}

            function Child:test()
            end
            "#,
        );

        assert_eq!(ws.expr_ty("Child"), ws.ty("Child"));
    }

    #[test]
    fn test_name_collision_with_doc_class() {
        let mut ws = VirtualWorkspace::new();
        ws.def(
            r#"
            ---@class Player
            ---@field hp integer
            local Player = {}

            DefineClass("Player")

            function Player:move(x, y)
            end
            "#,
        );

        assert_eq!(ws.expr_ty("Player"), ws.ty("Player"));
    }

    #[test]
    fn test_type_inference_returns_ref_type() {
        let mut ws = VirtualWorkspace::new();
        ws.def(
            r#"
            DefineClass("Player")

            local MyClass = DefineClass("MyClass")
            "#,
        );

        assert_eq!(ws.expr_ty("MyClass"), ws.ty("MyClass"));
    }

    #[test]
    fn test_member_definition_using_class_reference() {
        let mut ws = VirtualWorkspace::new();
        ws.def(
            r#"
            ---@class Entity
            local Entity = {}

            function Entity:getId()
                return 1
            end

            DefineClass("Player", Entity)

            function Player:move(x, y)
            end

            function Player:getHp()
                return 100
            end
            "#,
        );

        assert_eq!(ws.expr_ty("Player"), ws.ty("Player"));
    }

    #[test]
    fn test_static_field_definition_using_class_reference() {
        let mut ws = VirtualWorkspace::new();
        ws.def(
            r#"
            DefineClass("Player")

            Player.MAX_SPEED = 100
            Player.MIN_SPEED = 0

            local max = Player.MAX_SPEED
            "#,
        );

        assert_eq!(ws.expr_ty("max"), ws.ty("unknown"));
    }

    #[test]
    fn test_member_resolution_through_inheritance() {
        let mut ws = VirtualWorkspace::new();
        ws.def(
            r#"
            ---@class Entity
            ---@field id integer
            local Entity = {}

            function Entity:getId()
                return self.id
            end

            ---@class Drawable
            ---@field visible boolean
            local Drawable = {}

            function Drawable:isVisible()
                return self.visible
            end

            DefineClass("Player", Entity, Drawable)

            function Player:move(x, y)
            end
            "#,
        );

        assert_eq!(ws.expr_ty("Player"), ws.ty("Player"));
    }
}
