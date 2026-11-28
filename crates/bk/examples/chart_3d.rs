use std::f64::consts::PI;

use bk::charts::Chart3D;
use bk::prelude::*;
use bk::views::group::GroupBox;

fn suzanne() -> (Vec<[f64; 3]>, Vec<[u32; 3]>) {
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    for line in include_str!("suzanne.obj").lines() {
        let mut fields = line.split_whitespace();
        match fields.next() {
            Some("v") => {
                if let [x, y, z] = fields.filter_map(|f| f.parse().ok()).collect::<Vec<f64>>()[..] {
                    vertices.push([x, y, z]);
                }
            }
            Some("f") => {
                let corners: Vec<u32> = fields
                    .filter_map(|f| f.parse::<u32>().ok()?.checked_sub(1))
                    .collect();
                triangles.extend(
                    (1..corners.len().saturating_sub(1))
                        .map(|i| [corners[0], corners[i], corners[i + 1]]),
                );
            }
            _ => {}
        }
    }
    (vertices, triangles)
}

fn ripple() -> Vec<Vec<f64>> {
    let n = 28;
    let at = |i: usize| (i as f64 / (n - 1) as f64 - 0.5) * 4.0 * PI;
    (0..n)
        .map(|row| {
            (0..n)
                .map(|column| {
                    let r = at(column).hypot(at(row)).max(1e-6);
                    r.sin() / r
                })
                .collect()
        })
        .collect()
}

fn clusters() -> Vec<[f64; 3]> {
    let mut seed = 7u64;
    let mut random = move || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as f64 / (1u64 << 31) as f64 * 2.0 - 1.0
    };
    let centers = [[-0.5, -0.4, 0.3], [0.5, 0.5, -0.2], [0.1, -0.1, -0.6]];
    (0..240)
        .map(|i| centers[i % 3].map(|c| c + random() * 0.35))
        .collect()
}

fn titled(title: &'static str, chart: Chart3D) -> GroupBox {
    GroupBox::new(Some(title.into())).child(chart)
}

fn main() -> Result<(), RunError> {
    Application::new("com.example.chart-3d")
        .window("Chart3D", || {
            let (vertices, triangles) = suzanne();
            ScrollView::new().child(
                VStack::new()
                    .spacing(SPACE_4)
                    .child(titled(
                        "Suzanne",
                        Chart3D::mesh("Suzanne", &vertices, triangles).height(360.0),
                    ))
                    .child(titled(
                        "sin(r) / r",
                        Chart3D::surface("sin(r) / r", ripple()),
                    ))
                    .child(titled("Clusters", Chart3D::points("Clusters", clusters())))
                    .padding(SPACE_4),
            )
        })
        .options(|window| window.size((900, 760)))
        .run()
}
