//! Fichier contenant les interfaces de manipulation de triangles affichables par le moteur topi.

use sdl2::pixels::Color;
use sdl2::rect::FPoint;
use sdl2::render::{Vertex, WindowCanvas};
use super::Renderable;
use super::line::Line;
use super::circle::FilledCircle;

/// Triangle plein affichable par topi.
pub struct FilledTriangle {
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    x3: i32,
    y3: i32,
    color: Color
}

impl FilledTriangle {
    /// Construit un nouveau triangle à partir des coordonnées de ses sommets et de sa couleur.
    ///
    /// # Arguments
    /// * `x1` coordonnée en x de son premier sommet.
    /// * `y1` coordonnée en y de son premier sommet.
    /// * `x2` coordonnée en x de son second sommet.
    /// * `y2` coordonnée en y de son second sommet.
    /// * `x3` coordonnée en x de son dernier sommet.
    /// * `y3` coordonnée en y de son dernier sommet.
    /// * `color` couleur du nouveau triangle (elle lui est uniforme).
    ///
    /// # Return
    /// Instance vers le nouveau triangle affichable.
    #[inline]
    pub fn new(x1: i32, y1: i32, x2: i32, y2: i32, x3: i32, y3: i32, color: Color) -> Self {
        Self { x1, y1, x2, y2, x3, y3, color }
    }
}

/// Interface vers l'affichage de topi.
impl Renderable for FilledTriangle {
    fn display(&self, canvas: &mut WindowCanvas) {
        let vertices = [
            Vertex {
                position: FPoint::new(self.x1 as f32, self.y1 as f32),
                tex_coord: FPoint::new(0f32, 0f32),
                color: self.color
            },

            Vertex {
                position: FPoint::new(self.x2 as f32, self.y2 as f32),
                tex_coord: FPoint::new(0f32, 0f32),
                color: self.color
            },

            Vertex {
                position: FPoint::new(self.x3 as f32, self.y3 as f32),
                tex_coord: FPoint::new(0f32, 0f32),
                color: self.color
            }
        ];

        let indices = [0, 1, 2];
        canvas.render_geometry(&vertices, None, &indices)
            .expect("Failed to render the required triangle.");
    }
}

/// Triangle vide d'une certaine épaisseur.
pub struct Triangle {
    sides: [Line; 3],
    triangle_joints: [FilledTriangle; 3],
    circle_joints: [FilledCircle; 3]
}

impl Triangle {
    /// Construit un nouveau triangle vide.
    ///
    /// # Arguments
    /// * `a` coordonnée du premier point du triangle.
    /// * `b` coordonnée du second point du triangle.
    /// * `c` coordonnée du troisième point du triangle.
    /// * `thickness` épaisseur du triangle vide.
    /// * `color` couleur du triangle vide.
    ///
    /// # Return
    /// Instance vers le nouveau triangle. affichable par topi.
    pub fn new(
        a: (i32, i32),
        b: (i32, i32),
        c: (i32, i32),
        thickness: u32,
        color: Color,
    ) -> Self {
        let area = (b.0 - a.0) as f64 * (c.1 - a.1) as f64
            - (b.1 - a.1) as f64 * (c.0 - a.0) as f64;

        assert!(area != 0.0, "These three points must form a triangle.");

        let orientation = if area > 0.0 { 1.0 } else { -1.0 };
        let half_width = thickness as f64 / 2.0;

        // Arrondi vers le haut pour que les disques couvrent toute l'épaisseur.
        let joint_radius = (thickness / 2 + thickness % 2) as f64;

        Self {
            sides: [
                Line::new(a.0, a.1, b.0, b.1, thickness, color),
                Line::new(b.0, b.1, c.0, c.1, thickness, color),
                Line::new(c.0, c.1, a.0, a.1, thickness, color),
            ],

            triangle_joints: [
                Self::miter_joint(c, a, b, half_width, orientation, color),
                Self::miter_joint(a, b, c, half_width, orientation, color),
                Self::miter_joint(b, c, a, half_width, orientation, color),
            ],

            circle_joints: [
                FilledCircle::new(a.0, a.1, joint_radius, color),
                FilledCircle::new(b.0, b.1, joint_radius, color),
                FilledCircle::new(c.0, c.1, joint_radius, color)
            ]
        }
    }

    /// Calcul et renvoie un triangle plein remplissant les pointes extérieurs d'un triangle vide.
    fn miter_joint(
        prev: (i32, i32),
        p: (i32, i32),
        next: (i32, i32),
        half_width: f64,
        orientation: f64,
        color: Color,
    ) -> FilledTriangle {
        let unit = |x: f64, y: f64| {
            let len = (x * x + y * y).sqrt();
            (x / len, y / len)
        };

        // Normales dirigées vers l'extérieur du triangle.
        let (n1x, n1y) = unit(
            orientation * (p.1 - prev.1) as f64,
            -orientation * (p.0 - prev.0) as f64,
        );
        let (n2x, n2y) = unit(
            orientation * (next.1 - p.1) as f64,
            -orientation * (next.0 - p.0) as f64,
        );

        // Direction de la pointe de l'onglet.
        let (mx, my) = unit(n1x + n2x, n1y + n2y);
        let denom = mx * n2x + my * n2y;

        // Points extérieurs des deux bandes, au sommet p.
        let p1 = (
            p.0 as f64 + n1x * half_width,
            p.1 as f64 + n1y * half_width,
        );
        let p2 = (
            p.0 as f64 + n2x * half_width,
            p.1 as f64 + n2y * half_width,
        );

        // Intersection des bords décalés : la pointe de l'onglet.
        let miter_length = half_width / denom;
        let tip = (
            p.0 as f64 + mx * miter_length,
            p.1 as f64 + my * miter_length,
        );

        FilledTriangle::new(
            p1.0.round() as i32, p1.1.round() as i32,
            p2.0.round() as i32, p2.1.round() as i32,
            tip.0.round() as i32, tip.1.round() as i32,
            color,
        )
    }
}

/// Interface vers l'affichage de topi.
impl Renderable for Triangle {
    fn display(&self, canvas: &mut WindowCanvas) {
        // On dessine d'abord les côtés.
        for side in &self.sides {
            side.display(canvas);
        }

        // Puis on affiche les joints.
        for joint in &self.triangle_joints {
            joint.display(canvas);
        }

        for joint in &self.circle_joints {
            joint.display(canvas);
        }
    }
}

