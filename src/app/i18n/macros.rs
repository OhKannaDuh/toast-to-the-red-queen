#[allow(unused_macros)]
macro_rules! t {
    // --------------------------------------------------
    // Normal
    // --------------------------------------------------
    ($i18n:expr, $key:literal) => {
        $i18n.t($key)
    };

    ($i18n:expr, $key:literal, { $($k:ident => $v:expr),* $(,)? }) => {
        $i18n.t_with_args(
            $key,
            &[ $((stringify!($k), &$v as &dyn ::std::string::ToString)),* ]
        )
    };

    // --------------------------------------------------
    // Gender
    // --------------------------------------------------
    ($i18n:expr, $key:literal, gender = $gender:expr) => {
        $i18n.t_with_gender($key, $gender)
    };

    ($i18n:expr, $key:literal, gender = $gender:expr, { $($k:ident => $v:expr),* $(,)? }) => {
        $i18n.t_with_gender_and_args(
            $key,
            $gender,
            &[ $((stringify!($k), &$v as &dyn ::std::string::ToString)),* ],
        )
    };

    // --------------------------------------------------
    // Gender + Plural
    // --------------------------------------------------
    ($i18n:expr, $key:literal, gender = $gender:expr, $count:expr) => {
        $i18n.t_with_gender_and_plural(
            $key,
            $gender,
            $count as usize
        )
    };

    // --------------------------------------------------
    // Plural
    // --------------------------------------------------
    ($i18n:expr, $key:literal, $count:expr) => {
        $i18n.t_with_plural($key, $count as usize)
    };

    ($i18n:expr, $key:literal, $count:expr, { $($k:ident => $v:expr),* $(,)? }) => {
        $i18n.t_with_plural_args(
            $key,
            $count as usize,
            &[ $((stringify!($k), &$v as &dyn ::std::string::ToString)),* ],
        )
    };
}

#[allow(unused_imports)]
pub(super) use t;
