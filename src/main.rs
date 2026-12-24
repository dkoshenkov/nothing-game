mod scene;
use bevy::{
    core_pipeline::tonemapping::Tonemapping, input::mouse::AccumulatedMouseMotion, prelude::*,
};
use scene::rnd;
const SKY: Color = Color::srgb(0.79, 0.806, 0.875);
fn main() {
    App::new()
        .insert_resource(ClearColor(SKY))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Выхино • Следующий поезд".into(),
                fit_canvas_to_parent: true,
                canvas: Some("#game".into()),
                resolution: (1280_f32, 760_f32).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(Game {
            elapsed: load_time(),
            ..default()
        })
        .add_systems(Startup, setup)
        .add_systems(Update, (play, crowd, hud).chain())
        .run();
}
#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}
#[cfg(target_arch = "wasm32")]
fn saved() -> Option<String> {
    storage()?.get_item("vyhino.wait").ok()?
}
#[cfg(not(target_arch = "wasm32"))]
fn saved() -> Option<String> {
    std::fs::read_to_string("vyhino.save").ok()
}
fn load_time() -> f64 {
    saved()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or_default() as f64
}
fn save(t: f64) {
    let s = (t as u32).to_string();
    #[cfg(target_arch = "wasm32")]
    if let Some(db) = storage() {
        let _ = db.set_item("vyhino.wait", &s);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = std::fs::write("vyhino.save", s);
}
#[derive(Resource, Default)]
struct Game {
    elapsed: f64,
    active: bool,
    phone: bool,
    awards: bool,
    yaw: f32,
    pitch: f32,
    zoom: bool,
    steps: f32,
}
#[derive(Component)]
struct Passenger {
    pos: Vec3,
    id: usize,
    angle: f32,
    start: f32,
}
#[derive(Component, PartialEq, Clone, Copy)]
enum OverlayPart {
    Badge,
    ClockFace,
    Title,
    Sub,
    Start,
    Hint,
    Line,
    Phone,
}
fn setup(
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
    for id in 0..4400 {
        let row = id / 11;
        let col = id % 11;
        let other = row >= 200;
        let z = (row % 200) as f32 * 0.733 - 73.2 + rnd(id + 10) * 0.22;
        if z.abs() > 59. || (other && col > 4) {
            continue;
        }
        let x = 1.09 + col as f32 * 0.619 + rnd(id + 72) * 0.16;
        if !other && (z.abs() < 1.2 && x < 2.65 || (z + 2.).abs() < 1.65 && x < 1.6) {
            continue;
        }
        let x = if other { -8. - x } else { x };
        let angle = (if other { -1.57 } else { 1.57 }) + (rnd(id + 22) - 0.5) * 2.65;
        let pos = Vec3::new(x, 0., z);
        let model = if other || z.abs() > 19. {
            32 + id % 16
        } else {
            (rnd(id + 25) * 32.) as usize
        };
        let start = if other || rnd(id + 334) < 0.78 {
            0.
        } else {
            30. * (1. + (rnd(id + 123) * 6.).floor())
        };
        commands.spawn((
            Mesh3d(models[model].clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_translation(pos)
                .with_rotation(Quat::from_rotation_y(angle))
                .with_scale(Vec3::new(0.94, 0.87 + rnd(id + 41) * 0.19, 0.94)),
            Passenger {
                pos,
                id,
                angle,
                start,
            },
            if start > 0. {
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
    let font = fonts.add(Font::try_from_bytes(include_bytes!("font.ttf").to_vec()).unwrap());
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
fn play(
    mut g: ResMut<Game>,
    key: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    time: Res<Time<Real>>,
    cam: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
    people: Query<(&Passenger, &Visibility)>,
) {
    use KeyCode::*;
    let (mut t, mut p) = cam.into_inner();
    let dt = time.delta_secs().min(0.08);
    if key.just_pressed(Escape) {
        if g.phone || g.awards {
            g.phone = false;
            g.awards = false;
        } else {
            g.active = false;
        }
    }
    if key.just_pressed(KeyH) {
        g.awards = !g.awards;
        g.phone = false;
    }
    if !g.active {
        t.translation = Vec3::new(0.88, 1.72, 0.);
        t.rotation = Quat::from_rotation_y(0.055 + 0.018 * (time.elapsed_secs() * 0.22).sin())
            * Quat::from_rotation_x(0.062);
        if let Projection::Perspective(ref mut f) = *p {
            f.fov = 1.13;
        }
        if key.just_pressed(KeyR) {
            g.elapsed = 0.;
            save(0.);
        }
        if key.just_pressed(Enter)
            || mouse.just_pressed(MouseButton::Left)
            || key.just_pressed(Space)
        {
            g.active = true;
            g.awards = false;
            g.yaw = 0.055;
            g.pitch = 0.062;
        }
        return;
    }
    let last = g.elapsed as u32;
    g.elapsed += time.delta_secs_f64();
    if g.elapsed as u32 != last {
        save(g.elapsed);
    }
    if key.just_pressed(Tab) || key.just_pressed(KeyE) {
        g.phone = !g.phone;
        g.awards = false;
    }
    if g.phone || g.awards {
        return;
    }
    let axis = |a, b| key.pressed(a) as i32 as f32 - key.pressed(b) as i32 as f32;
    let drag = if mouse.pressed(MouseButton::Left) {
        motion.delta * 0.004
    } else {
        Vec2::ZERO
    };
    g.yaw += axis(ArrowLeft, ArrowRight) * dt * 1.6 - drag.x;
    g.pitch = (g.pitch + axis(ArrowUp, ArrowDown) * dt - drag.y).clamp(-1.28, 1.18);
    g.zoom = mouse.pressed(MouseButton::Right) || key.pressed(KeyF);
    if let Projection::Perspective(ref mut f) = *p {
        f.fov = if g.zoom { 0.62 } else { 1.13 };
    }
    let yaw = Quat::from_rotation_y(g.yaw);
    let walk = yaw * Vec3::new(axis(KeyD, KeyA), 0., axis(KeyS, KeyW)).normalize_or_zero();
    let sec = g.elapsed as f32;
    let mut pos = t.translation;
    pos += walk * dt * 2.15 / (1. + sec / 85.);
    if wave(sec) > 0. {
        pos.x -= wave(sec) * dt * 0.32;
    }
    for (a, v) in &people {
        if *v == Visibility::Hidden || (a.pos.z - pos.z).abs() > 1. {
            continue;
        }
        let diff = Vec3::new(pos.x - a.pos.x, 0., pos.z - a.pos.z);
        let d = diff.length();
        if d < 0.435 {
            pos += diff.normalize_or_zero() * (0.435 - d) * 0.64;
        }
    }
    pos.x = pos.x.clamp(0.78, 7.53);
    pos.z = pos.z.clamp(-16., 16.);
    for x in [2.95, 6.85] {
        let d = Vec2::new(pos.x - x, (pos.z - 1. + 3.).rem_euclid(6.) - 3.);
        if d.length() < 0.46 {
            let a = d.normalize_or_zero() * (0.46 - d.length());
            pos.x += a.x;
            pos.z += a.y;
        }
    }
    g.steps += (t.translation - pos).xz().length();
    pos.y = 1.69 + 0.015 * (sec * 2.).sin() + 0.033 * (g.steps * 9.).sin() * walk.length();
    t.translation = pos;
    t.rotation = yaw * Quat::from_rotation_x(g.pitch);
}
fn wave(t: f32) -> f32 {
    (1. - (t % 30. - 18.).abs() / 1.7).max(0.)
}
fn crowd(
    g: Res<Game>,
    time: Res<Time<Real>>,
    mut q: Query<(&Passenger, &mut Transform, &mut Visibility)>,
) {
    let s = g.elapsed as f32;
    let clock = time.elapsed_secs();
    for (a, mut t, mut v) in &mut q {
        if s < a.start {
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
        let arrival = if a.start > 0. {
            (1. - (s - a.start) / 4.).max(0.)
        } else {
            0.
        };
        t.translation.x =
            a.pos.x + arrival * (7.6 - a.pos.x) + 0.029 * (clock * 1.8 + phase).sin() - 0.15 * w;
        t.translation.z = a.pos.z + 0.035 * (clock + phase).sin();
        t.rotation =
            Quat::from_rotation_y(a.angle * (1. - w) + 0.12 * (clock * 0.68 + phase).sin());
    }
}
fn clock(s: u32) -> String {
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}
fn hud(
    g: Res<Game>,
    window: Single<&Window>,
    mut panels: Query<&mut Visibility>,
    mut q: Query<(&OverlayPart, &mut Text, &ChildOf, &mut TextFont)>,
) {
    let s = g.elapsed as u32;
    let now = clock((29820 + s % 86400) % 86400);
    let scale = (window.height() / 800.)
        .min(window.width() / 950.)
        .clamp(0.65, 1.35);
    let message = match s % 30 {
        0..=4 if s >= 30 => "От турникетов ещё толпа идёт. Подвиньтесь, пожалуйста.",
        5..=10 => [
            "Сегодня ещё свободно.",
            "Извините, а метро давно не было?",
            "Я уже в метро. Через пятнадцать минут буду.",
            "Рюкзак снимите!",
            "На Рязанке вообще никто не войдёт.",
            "Надо было через Котельники ехать.",
        ][(s as usize / 30) % 6],
        16..=19 => "ЕДЕТ!",
        20..=23 => "…Показалось.",
        25..=29 => [
            "Следующий пустой будет, я отвечаю.",
            "Для вашего удобства интервал движения увеличен.",
            "Уважаемые пассажиры! Не теряйте надежду.",
        ][(s as usize / 30) % 3],
        _ => "",
    };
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
                for (n, title) in [
                    (1, "Москвич"),
                    (18, "А вдруг?"),
                    (60, "Сегодня свободно"),
                    (180, "Свой среди чужих"),
                    (600, "Я уже в метро"),
                    (3600, "Местный житель"),
                ] {
                    a += &format!(
                        "\n{}   {}    ·    {} с",
                        if s >= n { "+" } else { "−" },
                        title,
                        n
                    );
                }
                a + "\n−   Уехать    ·    никогда\n"
            }
            Phone => format!(
                "{}       ПН      87%\n\nТРАНСПОРТ\nВыхино  »  Рязанский проспект\nБлижайший поезд          1 мин\n\nРАБОЧИЙ ЧАТ\n{}\n\nЖду  {}\nНа платформе  {} чел.\nЛичное пространство  {} см²\n",
                now,
                match s {
                    0..=30 => "Начальник   Ты где?",
                    31..=120 => "Вы   Уже в метро!",
                    121..=300 => "Начальник   Ты всё ещё там?",
                    _ => "Начальник   Ты же на удалёнке.",
                },
                clock(s),
                1847 + ((s / 30) as u64) * 251,
                1200 / (s as u64 + 1)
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
    assert_eq!(wave(18.), 1.);
    assert_eq!(wave(30.), 0.);
}
