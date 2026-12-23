//! Layer hint: the keys of the held layer, sent by the settings process to
//! the Spell worker, which shows them above all windows without taking the
//! keyboard focus or pointer input.

use crate::ui::{Assignment, LayerKeyCell};
use serde::{Deserialize, Serialize};
use slint::{ModelRc, VecModel};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayerHint {
    pub name: String,
    /// Grid slots of each hand in row order; `None` is an empty slot.
    pub left: Vec<Option<HintKey>>,
    pub right: Vec<Option<HintKey>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HintKey {
    pub label: String,
    pub kind: HintKind,
    pub action: String,
    pub emoji: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HintKind {
    Inherit,
    Suppress,
    Action,
}

impl LayerHint {
    pub fn from_cells(name: String, left: &[LayerKeyCell], right: &[LayerKeyCell]) -> Self {
        let keys = |cells: &[LayerKeyCell]| cells.iter().map(HintKey::from_cell).collect();
        Self {
            name,
            left: keys(left),
            right: keys(right),
        }
    }

    pub fn left_cells(&self) -> ModelRc<LayerKeyCell> {
        cells(&self.left)
    }

    pub fn right_cells(&self) -> ModelRc<LayerKeyCell> {
        cells(&self.right)
    }
}

impl HintKey {
    fn from_cell(cell: &LayerKeyCell) -> Option<Self> {
        (cell.index >= 0).then(|| Self {
            label: cell.label.to_string(),
            kind: match cell.kind {
                Assignment::Swallow => HintKind::Suppress,
                Assignment::Action => HintKind::Action,
                _ => HintKind::Inherit,
            },
            action: cell.action.to_string(),
            emoji: cell.emoji,
        })
    }
}

fn cells(keys: &[Option<HintKey>]) -> ModelRc<LayerKeyCell> {
    let cells: Vec<LayerKeyCell> = keys
        .iter()
        .enumerate()
        .map(|(index, key)| match key {
            None => LayerKeyCell {
                index: -1,
                ..Default::default()
            },
            Some(key) => LayerKeyCell {
                index: index as i32,
                label: key.label.as_str().into(),
                kind: match key.kind {
                    HintKind::Inherit => Assignment::Transparent,
                    HintKind::Suppress => Assignment::Swallow,
                    HintKind::Action => Assignment::Action,
                },
                action: key.action.as_str().into(),
                emoji: key.emoji,
                ..Default::default()
            },
        })
        .collect();
    ModelRc::new(VecModel::from(cells))
}

#[cfg(test)]
mod tests {
    use super::*;
    use slint::Model;

    #[test]
    fn round_trips_cells_and_serde() {
        let left = [
            LayerKeyCell {
                index: -1,
                ..Default::default()
            },
            LayerKeyCell {
                index: 1,
                label: "A".into(),
                kind: Assignment::Action,
                action: "Ctrl+C".into(),
                emoji: false,
                ..Default::default()
            },
        ];
        let right = [
            LayerKeyCell {
                index: 0,
                label: "B".into(),
                kind: Assignment::Swallow,
                action: "".into(),
                emoji: false,
                ..Default::default()
            },
            LayerKeyCell {
                index: 1,
                label: "C".into(),
                kind: Assignment::Transparent,
                action: "😀".into(),
                emoji: true,
                ..Default::default()
            },
        ];

        let hint = LayerHint::from_cells("nav".into(), &left, &right);
        let json = serde_json::to_string(&hint).expect("serialize");
        let decoded: LayerHint = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(decoded, hint);

        let left_out = decoded.left_cells();
        assert_eq!(left_out.row_count(), 2);
        assert_eq!(left_out.row_data(0).unwrap().index, -1);
        let a = left_out.row_data(1).unwrap();
        assert_eq!(a.index, 1);
        assert_eq!(a.label, "A");
        assert_eq!(a.kind, Assignment::Action);
        assert_eq!(a.action, "Ctrl+C");
        assert!(!a.emoji);

        let right_out = decoded.right_cells();
        assert_eq!(right_out.row_count(), 2);
        assert_eq!(right_out.row_data(0).unwrap().kind, Assignment::Swallow);
        let c = right_out.row_data(1).unwrap();
        assert_eq!(c.kind, Assignment::Transparent);
        assert!(c.emoji);
    }
}
