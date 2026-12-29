macro_rules! scope {
    ($name:ident, $prefix:literal) => {
        scope!($name, "ui", $prefix);
    };
    ($name:ident, $namespace:literal, $prefix:literal) => {
        paste::paste! {
            pub struct [<$name Scope>];
            impl super::I18nPrefix for [<$name Scope>] {
                const NAMESPACE: &'static str = $namespace;
                const PREFIX: &'static str = $prefix;
            }

            pub type [<$name I18N>]<'w> = super::ScopedI18nParam<'w, [<$name Scope>]>;
        }
    };
}

// Generic
scope!(CardType, "card_type");

// Ui & Menus
scope!(CreateLobby, "create_lobby");
scope!(JoinLobby, "join_lobby");
scope!(TopBar, "top_bar");
scope!(MainMenu, "main_menu");

// Gameplay/Round Phases
scope!(Clearance, "clearance");
scope!(OperationReveal, "operation_reveal");
scope!(OperationTimer, "operation.timer");
scope!(RedQueenInfo, "red_queen_info");
scope!(Reveal, "reveal");
scope!(RoleReveal, "role_reveal");
scope!(Voting, "voting");
