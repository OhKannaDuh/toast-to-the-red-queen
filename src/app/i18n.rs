use std::marker::PhantomData;

use bevy::ecs::system::{Res, SystemParam};
use bevy_intl::I18n;

pub mod scopes;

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
    pub fn t(&self, key: &str) -> String {
        let full = format!("{}.{}", P::PREFIX, key);
        self.i18n.translation(P::NAMESPACE).t(&full)
    }

    pub fn tu(&self, key: &str) -> String {
        self.t(key).to_uppercase()
    }

    pub fn t_with_args(&self, key: &str, args: &[(&str, &dyn ToString)]) -> String {
        let full = format!("{}.{}", P::PREFIX, key);
        self.i18n.translation(P::NAMESPACE).t_with_args(&full, args)
    }

    pub fn t_with_plural(&self, key: &str, count: usize) -> String {
        let full = format!("{}.{}", P::PREFIX, key);
        self.i18n
            .translation(P::NAMESPACE)
            .t_with_plural(&full, count)
    }

    pub fn t_with_plural_args(
        &self,
        key: &str,
        count: usize,
        args: &[(&str, &dyn ToString)],
    ) -> String {
        let full = format!("{}.{}", P::PREFIX, key);
        self.i18n
            .translation(P::NAMESPACE)
            .t_with_plural_args(&full, count, args)
    }
}
