//! Display Luminance & White-Point Uniformity Grid (3x3 = 9-point & 5x5 = 25-point)
//! evaluated against ISO 12646 center-relative luminance (%) and ΔE2000 tolerances.

use crate::cie::{Lab, delta_c_2000, delta_e_2000};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UniformityCell {
    pub row: u8,
    pub col: u8,
    pub measured: bool,
    pub luminance_nits: f64,
    pub cct_kelvin: f64,
    pub lab: [f64; 3],
    /// Signed percentage deviation vs center cell luminance (`(L - L_center) / L_center * 100`).
    pub luminance_delta_pct: f64,
    /// Full CIEDE2000 deviation vs center cell.
    pub delta_e_to_center: f64,
    /// Chromaticity-only ΔC2000 (isolates white-point tint from luminance falloff).
    #[serde(default)]
    pub delta_c_to_center: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UniformityGrid {
    /// 3 (9-point) or 5 (25-point).
    pub side: u8,
    pub selected_row: u8,
    pub selected_col: u8,
    pub cells: Vec<UniformityCell>,
}

impl Default for UniformityGrid {
    fn default() -> Self {
        Self::new(3)
    }
}

impl UniformityGrid {
    pub fn new(side: u8) -> Self {
        let side = if side >= 5 { 5 } else { 3 };
        let center = side / 2;
        let mut cells = Vec::with_capacity((side as usize) * (side as usize));
        for r in 0..side {
            for c in 0..side {
                cells.push(UniformityCell {
                    row: r,
                    col: c,
                    measured: false,
                    luminance_nits: 0.0,
                    cct_kelvin: 6500.0,
                    lab: [100.0, 0.0, 0.0],
                    luminance_delta_pct: 0.0,
                    delta_e_to_center: 0.0,
                    delta_c_to_center: 0.0,
                });
            }
        }
        Self {
            side,
            selected_row: center,
            selected_col: center,
            cells,
        }
    }

    pub fn center_index(&self) -> usize {
        let mid = (self.side / 2) as usize;
        mid * (self.side as usize) + mid
    }

    pub fn record_measurement(
        &mut self,
        row: u8,
        col: u8,
        luminance_nits: f64,
        cct_kelvin: f64,
        lab: [f64; 3],
    ) {
        if row >= self.side || col >= self.side {
            return;
        }
        let idx = (row as usize) * (self.side as usize) + (col as usize);
        if let Some(cell) = self.cells.get_mut(idx) {
            cell.measured = true;
            cell.luminance_nits = luminance_nits;
            cell.cct_kelvin = cct_kelvin;
            cell.lab = lab;
        }
        self.recompute_relative_metrics();
    }

    pub fn populate_reference_sample(&mut self, center_nits: f64, center_cct: f64) {
        let mid = (self.side as f64 - 1.0) * 0.5;
        let center_lab = [99.6, -0.1, 0.2];
        for r in 0..self.side {
            for c in 0..self.side {
                let dr = (r as f64 - mid) / mid.max(1.0);
                let dc = (c as f64 - mid) / mid.max(1.0);
                let dist2 = dr * dr + dc * dc;
                // Realistic gentle IPS/OLED corner vignette (-3%.. -7%) and mild warm/cool tint
                let nits = center_nits * (1.0 - 0.032 * dist2 - 0.008 * dc);
                let cct = center_cct + 35.0 * dc - 25.0 * dr;
                let lab = [
                    center_lab[0] - 1.4 * dist2,
                    center_lab[1] + 0.45 * dc,
                    center_lab[2] - 0.55 * dr,
                ];
                self.record_measurement(r, c, nits, cct, lab);
            }
        }
    }

    pub fn recompute_relative_metrics(&mut self) {
        let c_idx = self.center_index();
        let Some(center) = self.cells.get(c_idx).cloned() else {
            return;
        };
        let ref_nits = center.luminance_nits;
        let ref_lab = Lab {
            l: center.lab[0],
            a: center.lab[1],
            b: center.lab[2],
        };

        for cell in &mut self.cells {
            if center.measured && ref_nits > 0.0 && cell.measured {
                cell.luminance_delta_pct = ((cell.luminance_nits - ref_nits) / ref_nits) * 100.0;
                let cell_lab = Lab {
                    l: cell.lab[0],
                    a: cell.lab[1],
                    b: cell.lab[2],
                };
                cell.delta_e_to_center = delta_e_2000(cell_lab, ref_lab);
                cell.delta_c_to_center = delta_c_2000(cell_lab, ref_lab);
            } else {
                cell.luminance_delta_pct = 0.0;
                cell.delta_e_to_center = 0.0;
                cell.delta_c_to_center = 0.0;
            }
        }
    }

    pub fn max_luminance_delta_pct(&self) -> f64 {
        self.cells
            .iter()
            .filter(|c| c.measured)
            .map(|c| c.luminance_delta_pct.abs())
            .fold(0.0_f64, f64::max)
    }

    pub fn max_delta_e(&self) -> f64 {
        self.cells
            .iter()
            .filter(|c| c.measured)
            .map(|c| c.delta_c_to_center)
            .fold(0.0_f64, f64::max)
    }

    pub fn max_full_delta_e(&self) -> f64 {
        self.cells
            .iter()
            .filter(|c| c.measured)
            .map(|c| c.delta_e_to_center)
            .fold(0.0_f64, f64::max)
    }

    pub fn is_complete(&self) -> bool {
        !self.cells.is_empty() && self.cells.iter().all(|cell| cell.measured)
    }

    /// ISO 12646 uniformity criterion: max luminance deviation <= 10% and chromaticity ΔC <= 3.0.
    pub fn iso12646_passed(&self) -> bool {
        self.is_complete()
            && self.cells.iter().all(|cell| {
                cell.luminance_nits.is_finite()
                    && cell.luminance_nits > 0.0
                    && cell.luminance_delta_pct.abs() <= 10.0
                    && cell.delta_c_to_center <= 3.0
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_9pt_and_25pt_uniformity_against_center() {
        let mut g3 = UniformityGrid::default();
        assert_eq!(g3.cells.len(), 9);
        assert!(!g3.iso12646_passed());
        g3.populate_reference_sample(120.0, 6505.0);
        assert!(g3.iso12646_passed());
        assert!(g3.cells[g3.center_index()].luminance_delta_pct.abs() < 1e-6);

        let mut g5 = UniformityGrid::new(5);
        g5.populate_reference_sample(120.0, 6500.0);
        assert_eq!(g5.cells.len(), 25);
        assert!(g5.max_luminance_delta_pct() > 1.0);
    }

    #[test]
    fn a_partial_grid_or_invalid_center_cannot_pass() {
        let mut grid = UniformityGrid::new(3);
        grid.record_measurement(0, 3, 120.0, 6500.0, [100.0, 0.0, 0.0]);
        assert!(!grid.cells[3].measured);
        grid.record_measurement(1, 1, 120.0, 6500.0, [100.0, 0.0, 0.0]);
        assert!(!grid.iso12646_passed());
        grid.populate_reference_sample(120.0, 6500.0);
        grid.record_measurement(1, 1, 0.0, 6500.0, [100.0, 0.0, 0.0]);
        assert!(!grid.iso12646_passed());
    }
}
