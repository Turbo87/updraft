use crate::Core;
use crate::effect::Effect;
use crate::time::Timestamp;

pub(crate) mod private {
    /// Keeps other crates from implementing [`Input`](super::Input).
    pub trait Sealed {}
}

/// A command, an event, or a query that the shell sends to the [`Core`] with
/// [`Core::apply()`].
///
/// Only this crate implements the trait. Each input type is next to its implementation, in
/// `core` or in one of its submodules.
pub trait Input: private::Sealed + Clone + Send + 'static {
    type Response: Send + 'static;

    #[doc(hidden)]
    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response>;
}

/// The result of an [`Input`].
#[derive(Clone, Debug, PartialEq)]
pub struct Update<R> {
    /// The work that the shell must do, in this order.
    pub effects: Vec<Effect>,
    pub response: R,
}

impl Update<()> {
    pub fn empty() -> Self {
        Self::effects(Vec::new())
    }

    pub fn effects(effects: Vec<Effect>) -> Self {
        Self {
            effects,
            response: (),
        }
    }

    pub fn with_response<R>(self, response: R) -> Update<R> {
        Update {
            effects: self.effects,
            response,
        }
    }
}
