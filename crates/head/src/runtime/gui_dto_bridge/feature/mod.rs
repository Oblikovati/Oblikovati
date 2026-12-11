// SPDX-License-Identifier: GPL-2.0-only
//! Boundary conversions for Part feature dialog view-model DTOs (#4308).

mod enums;
mod structs;
mod structs_ext;

/// Convert a domain/legacy feature DTO into its GUI view-model counterpart.
pub(crate) trait ToGui<T> {
    fn to_gui(self) -> T;
}

/// Convert a GUI view-model feature DTO into its domain/legacy counterpart.
pub(crate) trait FromGui<T> {
    #[allow(clippy::wrong_self_convention)]
    fn from_gui(self) -> T;
}

impl<A, B> ToGui<Option<B>> for Option<A>
where
    A: ToGui<B>,
{
    fn to_gui(self) -> Option<B> {
        self.map(ToGui::to_gui)
    }
}

impl<A, B> FromGui<Option<B>> for Option<A>
where
    A: FromGui<B>,
{
    fn from_gui(self) -> Option<B> {
        self.map(FromGui::from_gui)
    }
}

impl<A, B> ToGui<Vec<B>> for Vec<A>
where
    A: ToGui<B>,
{
    fn to_gui(self) -> Vec<B> {
        self.into_iter().map(ToGui::to_gui).collect()
    }
}

impl<A, B> FromGui<Vec<B>> for Vec<A>
where
    A: FromGui<B>,
{
    fn from_gui(self) -> Vec<B> {
        self.into_iter().map(FromGui::from_gui).collect()
    }
}

impl<A, B, const N: usize> ToGui<[B; N]> for [A; N]
where
    A: ToGui<B>,
{
    fn to_gui(self) -> [B; N] {
        self.map(ToGui::to_gui)
    }
}

impl<A, B, const N: usize> FromGui<[B; N]> for [A; N]
where
    A: FromGui<B>,
{
    fn from_gui(self) -> [B; N] {
        self.map(FromGui::from_gui)
    }
}

macro_rules! bridge_enum {
    ($model:path => $gui:path { $($variant:ident),+ $(,)? }) => {
        impl $crate::runtime::gui_dto_bridge::feature::ToGui<$gui> for $model {
            fn to_gui(self) -> $gui {
                match self {
                    $(<$model>::$variant => <$gui>::$variant,)+
                }
            }
        }
        impl $crate::runtime::gui_dto_bridge::feature::FromGui<$model> for $gui {
            fn from_gui(self) -> $model {
                match self {
                    $(<$gui>::$variant => <$model>::$variant,)+
                }
            }
        }
    };
}
pub(super) use bridge_enum;

macro_rules! bridge_struct {
    ($model:path => $gui:path { copy: [$($cf:ident),* $(,)?], map: [$($mf:ident),* $(,)?] $(,)? }) => {
        impl $crate::runtime::gui_dto_bridge::feature::ToGui<$gui> for $model {
            fn to_gui(self) -> $gui {
                $gui {
                    $($cf: self.$cf,)*
                    $($mf: $crate::runtime::gui_dto_bridge::feature::ToGui::to_gui(self.$mf),)*
                }
            }
        }
        impl $crate::runtime::gui_dto_bridge::feature::FromGui<$model> for $gui {
            fn from_gui(self) -> $model {
                $model {
                    $($cf: self.$cf,)*
                    $($mf: $crate::runtime::gui_dto_bridge::feature::FromGui::from_gui(self.$mf),)*
                }
            }
        }
    };
}
pub(super) use bridge_struct;
