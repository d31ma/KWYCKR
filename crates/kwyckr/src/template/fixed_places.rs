use super::fixed_piece::FixedPiece;
use std::collections::BTreeMap;
use std::rc::Rc;

#[derive(Clone, Default)]
pub(super) struct FixedPlaces {
    pub(super) slots: BTreeMap<String, Rc<Vec<FixedPiece>>>,
    pub(super) outlet: Option<Rc<Vec<FixedPiece>>>,
}
