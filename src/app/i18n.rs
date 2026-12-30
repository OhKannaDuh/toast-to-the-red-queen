use std::marker::PhantomData;

use bevy::ecs::system::{Res, SystemParam};
use bevy_intl::I18n;

mod macros;
pub mod scopes;

#[allow(unused_imports)]
pub use macros::*;

#[allow(unused_imports)]
pub use scopes::*;

pub trait I18nPrefix: Send + Sync + 'static {
    const NAMESPACE: &'static str = "ui";
    const PREFIX: &'static str;
}

#[derive(SystemParam)]
pub struct ScopedI18nParam<'w, P: I18nPrefix> {
    i18n: Res<'w, I18n>,
    _marker: PhantomData<P>,
}

#[allow(dead_code)]
impl<P: I18nPrefix> ScopedI18nParam<'_, P> {
    fn key(&self, key: &str) -> String {
        format!("{}.{}", P::PREFIX, key)
    }

    pub(self) fn t(&self, key: &str) -> String {
        self.i18n.translation(P::NAMESPACE).t(&self.key(key))
    }

    pub(self) fn tu(&self, key: &str) -> String {
        self.t(key).to_uppercase()
    }

    pub(self) fn try_t(&self, key: &str) -> Option<String> {
        self.i18n.translation(P::NAMESPACE).try_t(&self.key(key))
    }

    pub(self) fn try_t_with_args(
        &self,
        key: &str,
        args: &[(&str, &dyn ToString)],
    ) -> Option<String> {
        self.i18n
            .translation(P::NAMESPACE)
            .try_t_with_args(&self.key(key), args)
    }

    pub(self) fn has(&self, key: &str) -> bool {
        self.i18n.translation(P::NAMESPACE).has(&self.key(key))
    }

    pub(self) fn t_with_args(&self, key: &str, args: &[(&str, &dyn ToString)]) -> String {
        self.i18n
            .translation(P::NAMESPACE)
            .t_with_args(&self.key(key), args)
    }

    pub(self) fn t_with_plural(&self, key: &str, count: usize) -> String {
        self.i18n
            .translation(P::NAMESPACE)
            .t_with_plural(&self.key(key), count)
    }

    pub(self) fn t_with_plural_args(
        &self,
        key: &str,
        count: usize,
        args: &[(&str, &dyn ToString)],
    ) -> String {
        self.i18n
            .translation(P::NAMESPACE)
            .t_with_plural_args(&self.key(key), count, args)
    }

    pub(self) fn t_with_plural_decimal(
        &self,
        key: &str,
        count: f64,
        args: &[(&str, &dyn ToString)],
    ) -> String {
        self.i18n
            .translation(P::NAMESPACE)
            .t_with_plural_decimal(&self.key(key), count, args)
    }

    pub(self) fn t_with_gender(&self, key: &str, gender: &str) -> String {
        self.i18n
            .translation(P::NAMESPACE)
            .t_with_gender(&self.key(key), gender)
    }

    pub(self) fn t_with_gender_and_args(
        &self,
        key: &str,
        gender: &str,
        args: &[(&str, &dyn ToString)],
    ) -> String {
        self.i18n
            .translation(P::NAMESPACE)
            .t_with_gender_and_args(&self.key(key), gender, args)
    }

    pub(self) fn t_with_gender_and_plural(&self, key: &str, gender: &str, count: usize) -> String {
        self.i18n
            .translation(P::NAMESPACE)
            .t_with_gender_and_plural(&self.key(key), gender, count)
    }
}
