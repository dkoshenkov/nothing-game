mod scene;
use crate::logic::{Game, rnd, wave};
use bevy::{core_pipeline::tonemapping::Tonemapping, prelude::*};
pub const SKY: Color = Color::srgb(0.79, 0.806, 0.875);

#[derive(Component)]
pub struct PassengerId(usize);
#[derive(Component, PartialEq, Clone, Copy)]
pub enum OverlayPart {
    Badge,
    ClockFace,
    Title,
    Sub,
    Start,
    Hint,
    Line,
    Phone,
}
pub fn setup(
    g: Res<Game>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut fonts: ResMut<Assets<Font>>,
) {
    let mat = materials.add(StandardMaterial {
        unlit: true,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(scene::station())),
        MeshMaterial3d(mat.clone()),
    ));
    let models: Vec<_> = (0..48)
        .map(|i| meshes.add(scene::person(i, i >= 32)))
        .collect();

    for (index, a) in g.passengers.iter().enumerate() {
        let id = a.id;
        let model = if a.pos.x < 0. || a.pos.z.abs() > 19. {
            32 + id % 16
        } else {
            (rnd(id + 25) * 32.) as usize
        };
        commands.spawn((
            Mesh3d(models[model].clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_translation(a.pos)
                .with_rotation(Quat::from_rotation_y(a.angle))
                .with_scale(Vec3::new(0.94, 0.87 + rnd(id + 41) * 0.19, 0.94)),
            PassengerId(index),
            if !a.present(g.elapsed as f32) {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
        ));
    }
    commands.spawn((
        Camera3d::default(),
        Tonemapping::None,
        Projection::Perspective(PerspectiveProjection {
            fov: 1.13,
            ..default()
        }),
        DistanceFog {
            color: SKY,
            falloff: FogFalloff::Linear {
                start: 3.,
                end: 64.,
            },
            ..default()
        },
        Transform::from_xyz(1.05, 1.71, 0.),
    ));
    let font = fonts.add(Font::try_from_bytes(include_bytes!("../font.ttf").to_vec()).unwrap());
    use OverlayPart::*;
    for (l, x, y, size, txt) in [
        (Badge, 4., 5., 19., "7    ВЫХИНО   /   В ЦЕНТР"),
        (ClockFace, 4., 5., 19., ""),
        (Title, 4., 52., 80., "ВЫХИНО"),
        (Sub, 4., 65., 24., "Симулятор ожидания метро"),
        (Start, 4., 75., 23., ""),
        (Hint, 4., 92., 17., ""),
        (Line, 4., 78., 21., ""),
        (Phone, 4., 17., 22., ""),
    ] {
        let bg = match l {
            Badge => Color::srgb_u8(132, 53, 169),
            Start => Color::srgb_u8(255, 195, 69),
            Title | Sub => Color::srgba(0.028, 0.047, 0.094, 0.88),
            _ => Color::srgba(0.028, 0.047, 0.094, 0.93),
        };
        let mut node = Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(y),
            max_width: Val::Percent(92.),
            padding: UiRect::axes(Val::Px(14.), Val::Px(if l == Start { 12. } else { 5. })),
            ..default()
        };
        if matches!(l, ClockFace | Phone) {
            node.right = Val::Percent(x)
        } else {
            node.left = Val::Percent(x)
        }
        commands
            .spawn((node, BackgroundColor(bg), BorderRadius::all(Val::Px(5.))))
            .with_child((
                l,
                Text::new(txt),
                TextFont {
                    font: font.clone(),
                    font_size: size,
                    ..default()
                },
                TextColor(if l == Start {
                    Color::srgb_u8(21, 24, 39)
                } else {
                    Color::WHITE
                }),
            ));
    }
}

pub fn camera(
    g: Res<Game>,
    time: Res<Time<Real>>,
    cam: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
) {
    let (mut t, mut p) = cam.into_inner();
    if let Projection::Perspective(f) = &mut *p {
        f.fov = if g.active && g.zoom { 0.62 } else { 1.13 };
    }
    if !g.active {
        t.translation = Vec3::new(0.88, 1.72, 0.);
        t.rotation = Quat::from_rotation_y(0.055 + 0.018 * (time.elapsed_secs() * 0.22).sin())
            * Quat::from_rotation_x(0.062);

        return;
    }
    t.translation = g.pos;
    t.translation.y = 1.69 + 0.015 * (g.elapsed as f32 * 2.).sin();
    if g.walking {
        t.translation.y += 0.033 * (g.steps * 9.).sin();
    }
    t.rotation = Quat::from_rotation_y(g.yaw) * Quat::from_rotation_x(g.pitch);
}
pub fn crowd(
    g: Res<Game>,
    time: Res<Time<Real>>,
    mut q: Query<(&PassengerId, &mut Transform, &mut Visibility)>,
) {
    let s = g.elapsed as f32;
    let clock = time.elapsed_secs();

    for (id, mut t, mut v) in &mut q {
        let a = &g.passengers[id.0];
        if !a.present(s) {
            if *v != Visibility::Hidden {
                *v = Visibility::Hidden;
            }
            continue;
        }
        if *v == Visibility::Hidden {
            *v = Visibility::Inherited
        }
        if a.pos.x < 0. || a.pos.z.abs() > 20. {
            continue;
        }
        let phase = a.id as f32 * 7.31;
        let w = wave(s - a.pos.z * 0.067);

        t.translation = a.position(s);
        t.translation.x += 0.029 * (clock * 1.8 + phase).sin() - 0.15 * w;
        t.translation.z = a.pos.z + 0.035 * (clock + phase).sin();
        t.rotation =
            Quat::from_rotation_y(a.angle * (1. - w) + 0.12 * (clock * 0.68 + phase).sin());
    }
}
fn clock(s: u32) -> String {
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}
pub fn hud(
    g: Res<Game>,
    window: Single<&Window>,
    mut panels: Query<&mut Visibility>,
    mut q: Query<(&OverlayPart, &mut Text, &ChildOf, &mut TextFont)>,
) {
    let s = g.seconds();
    let now = clock(g.time_of_day());
    let scale = (window.height() / 800.)
        .min(window.width() / 950.)
        .clamp(0.65, 1.35);

    let message = g.message();
    use OverlayPart::*;
    for (l, mut text, parent, mut f) in &mut q {
        let mut v = panels.get_mut(parent.parent()).unwrap();
        let show = match l {
            Badge | ClockFace => true,
            Title | Sub | Start => !g.active && !g.awards,
            Hint => true,
            Line => g.active && !g.phone && !g.awards && !message.is_empty(),
            Phone => g.phone || g.awards,
        };
        let vis = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *v != vis {
            *v = vis;
        }
        if !show {
            continue;
        }
        let size = match l {
            Title => 75.,
            Sub => 24.,
            Start => 23.,
            Line | Phone => 21.,
            Hint => 17.,
            _ => 19.,
        } * scale;
        if f.font_size != size {
            f.font_size = size;
        }
        let label = match l {
            ClockFace => format!("{}     −14 °C", now),
            Start => {
                if s > 0 {
                    format!("Продолжить ожидание   ·   {}", clock(s))
                } else {
                    "Начать ожидание    »".into()
                }
            }
            Hint if g.awards => "H   Закрыть достижения".into(),
            Hint if g.phone => "E   Убрать телефон".into(),
            Hint if !g.active => {
                "Enter   Играть       H   Достижения       R   Сбросить время".into()
            }
            Hint => format!(
                "{}    /    WASD   Шаг     Мышь + ЛКМ   Обзор     F   Вдаль     E   Телефон     H   Награды     Esc   Меню",
                clock(s)
            ),
            Line => message.into(),
            Phone if g.awards => {
                let mut a = String::from("ДОСТИЖЕНИЯ\n");

                for (n, title, earned) in g.achievements() {
                    a += &format!(
                        "\n{}   {}    ·    {} с",
                        if earned { "+" } else { "−" },
                        title,
                        n
                    );
                }
                a + "\n−   Уехать    ·    никогда\n"
            }
            Phone => format!(
                "{}       ПН      87%\n\nТРАНСПОРТ\nВыхино  »  Рязанский проспект\nБлижайший поезд          1 мин\n\nРАБОЧИЙ ЧАТ\n{}\n\nЖду  {}\nНа платформе  {} чел.\nЛичное пространство  {} см²\n",
                now,
                g.chat(),
                clock(s),
                g.population(),
                g.space()
            ),
            _ => continue,
        };
        if text.0 != label {
            text.0 = label;
        }
    }
}
#[test]
fn waiting() {
    assert_eq!(clock(3601), "01:00:01");
}
