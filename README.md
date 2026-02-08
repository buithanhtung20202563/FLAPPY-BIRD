# GIẢI THÍCH CHI TIẾT CODE FLAPPY BIRD

## 1. PHẦN KHAI BÁO VÀ HẰNG SỐ

```rust
use bevy::prelude::*;
use rand::Rng;
```
- `bevy::prelude::*`: Import tất cả các công cụ cơ bản của Bevy
- `rand::Rng`: Import thư viện random để tạo vị trí ngẫu nhiên cho ống

```rust
const WINDOW_WIDTH: f32 = 800.0;
const WINDOW_HEIGHT: f32 = 600.0;
const BIRD_SIZE: f32 = 30.0;
const PIPE_WIDTH: f32 = 80.0;
const PIPE_GAP: f32 = 180.0;
const GRAVITY: f32 = 1200.0;
const JUMP_VELOCITY: f32 = 400.0;
const PIPE_SPEED: f32 = 200.0;
```
Các hằng số điều chỉnh gameplay:
- `WINDOW_WIDTH/HEIGHT`: Kích thước cửa sổ game
- `BIRD_SIZE`: Kích thước con chim (30x30 pixel)
- `PIPE_WIDTH`: Độ rộng ống nước
- `PIPE_GAP`: Khoảng trống giữa 2 ống (180px - khoảng này chim phải bay qua)
- `GRAVITY`: Lực hấp dẫn (1200 pixel/giây² - càng cao càng rơi nhanh)
- `JUMP_VELOCITY`: Vận tốc nhảy khi nhấn Space (400 pixel/giây)
- `PIPE_SPEED`: Tốc độ ống di chuyển sang trái

---

## 2. HÀM MAIN - KHỞI TẠO GAME

```rust
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Flappy Bird".to_string(),
                resolution: (WINDOW_WIDTH as u32 WINDOW_HEIGHT as u32),
                resizable: false,
                ..default()
            }),
            ..default()
        })).run()
```
**Giải thích:**
- `App::new()`: Tạo ứng dụng Bevy mới
- `add_plugins(DefaultPlugins)`: Thêm các plugin mặc định (rendering, input, audio, v.v.)
- `WindowPlugin`: Cấu hình cửa sổ game
  - `title`: Tiêu đề cửa sổ
  - `resolution`: Kích thước 800x600
  - `resizable: false`: Không cho phép thay đổi kích thước

```rust
        .insert_resource(Score(0))
        .insert_resource(GameState::Playing)
```
**Resources - Dữ liệu toàn cục:**
- `Score(0)`: Điểm số bắt đầu từ 0
- `GameState::Playing`: Trạng thái game (đang chơi)

```rust
.add_systems(Startup, setup)
.add_systems(
    Update,
    (
        bird_movement,
        bird_input,
        pipe_movement,
        spawn_pipes,
        collision_detection,
        update_score_text,
        restart_game,
    ),
)
.run();
```
**Systems - Các hàm xử lý:**
- `Startup`: `setup` chạy 1 lần khi game bắt đầu
- `Update`: Các hàm chạy mỗi frame:
  - `bird_movement`: Di chuyển chim
  - `bird_input`: Xử lý phím Space
  - `pipe_movement`: Di chuyển ống
  - `spawn_pipes`: Tạo ống mới
  - `collision_detection`: Kiểm tra va chạm
  - `update_score_text`: Cập nhật điểm
  - `restart_game`: Xử lý restart

---

## 3. RESOURCES VÀ COMPONENTS

### Resources (Dữ liệu toàn cục)

```rust
#[derive(Resource)]
struct Score(u32);
```
- `Score`: Lưu điểm số (số nguyên không âm)
- Dùng `u32` vì điểm không thể âm

```rust
#[derive(Resource, PartialEq)]
enum GameState {
    Playing,
    GameOver,
}
```
- `GameState`: Trạng thái game
  - `Playing`: Đang chơi
  - `GameOver`: Kết thúc
- `PartialEq`: Cho phép so sánh `==`

### Components (Gắn vào Entity)

```rust
#[derive(Component)]
struct Bird {
    velocity: f32,
}
```
- `Bird`: Component đánh dấu entity là chim
- `velocity`: Vận tốc theo trục Y (dương = lên, âm = xuống)

```rust
#[derive(Component)]
struct Pipe;
```
- `Pipe`: Component đánh dấu entity là ống nước
- Không cần dữ liệu, chỉ cần đánh dấu

```rust
#[derive(Component)]
struct ScoreText;

#[derive(Component)]
struct GameOverText;
```
- `ScoreText`: Đánh dấu text hiển thị điểm
- `GameOverText`: Đánh dấu text "Game Over"

---

## 4. HÀM SETUP - KHỞI TẠO BAN ĐẦU

```rust
fn setup(mut commands: Commands) {
    // Camera
    commands.spawn(Camera2d);
```
**Camera:**
- `Camera2d`: Tạo camera 2D để render game
- `commands.spawn()`: Tạo entity mới

```rust
// Bird
commands.spawn((
    Bird { velocity: 0.0 },
    Sprite {
        color: Color::srgb(1.0, 0.8, 0.0),
        custom_size: Some(Vec2::new(BIRD_SIZE, BIRD_SIZE)),
        ..default()
    },
    Transform::from_xyz(-200.0, 0.0, 0.0),
));
```
**Tạo chim:**
- `Bird { velocity: 0.0 }`: Component Bird, vận tốc ban đầu = 0
- `Sprite`: Component để hiển thị hình
  - `color: Color::srgb(1.0, 0.8, 0.0)`: Màu vàng (R=1.0, G=0.8, B=0.0)
  - `custom_size`: Kích thước 30x30
- `Transform::from_xyz(-200.0, 0.0, 0.0)`: Vị trí
  - x = -200 (bên trái màn hình)
  - y = 0 (giữa màn hình)
  - z = 0 (layer mặc định)

```rust
// Score text
commands.spawn((
    ScoreText,
    Text::new("Score: 0"),
    TextFont {
        font_size: 40.0,
        ..default()
    },
    TextColor(Color::WHITE),
    Node {
        position_type: PositionType::Absolute,
        top: Val::Px(10.0),
        left: Val::Px(10.0),
        ..default()
    },
));
```
**Text điểm số:**
- `ScoreText`: Component đánh dấu
- `Text::new("Score: 0")`: Nội dung text
- `TextFont`: Font size 40
- `TextColor`: Màu trắng
- `Node`: Vị trí UI
  - `position_type: Absolute`: Vị trí tuyệt đối
  - `top: 10px, left: 10px`: Góc trên bên trái

---

## 5. BIRD_INPUT - XỬ LÝ NHẬP LIỆU

```rust
fn bird_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut bird_query: Query<&mut Bird>,
    game_state: Res<GameState>,
) {
```
**Tham số:**
- `keyboard`: Trạng thái bàn phím (chỉ đọc)
- `bird_query`: Query để lấy tất cả entity có component `Bird`
- `game_state`: Trạng thái game (chỉ đọc)

```rust
if *game_state == GameState::Playing {
    if keyboard.just_pressed(KeyCode::Space) {
        for mut bird in bird_query.iter_mut() {
            bird.velocity = JUMP_VELOCITY;
        }
    }
}
```
**Xử lý:**
1. Kiểm tra game đang chơi
2. Nếu vừa nhấn Space (`just_pressed`)
3. Với mỗi chim (thường chỉ 1)
4. Đặt vận tốc = 400 (nhảy lên)

**Lưu ý:** `just_pressed` chỉ true ở frame đầu tiên nhấn phím, không phải khi giữ phím

---

## 6. BIRD_MOVEMENT - DI CHUYỂN CHIM

```rust
fn bird_movement(
    time: Res<Time>,
    mut bird_query: Query<(&mut Transform, &mut Bird)>,
    game_state: Res<GameState>,
) 
```
**Tham số:**
- `time`: Thông tin về thời gian (delta time)
- `bird_query`: Query lấy Transform và Bird
- `game_state`: Trạng thái game

```rust
if *game_state == GameState::Playing 
    for (mut transform, mut bird) in bird_query.iter_mut() 
        bird.velocity -= GRAVITY * time.delta_secs();
```
**Áp dụng trọng lực:**
- `time.delta_secs()`: Thời gian từ frame trước (thường ~0.016s ở 60 FPS)
- `bird.velocity -= GRAVITY * delta_time`: Giảm vận tốc (rơi xuống)
- Công thức: `v = v - g*t`

**Ví dụ tính toán:**
- Frame 1: velocity = 400 (vừa nhảy)
- Frame 2: velocity = 400 - 1200*0.016 = 380.8
- Frame 3: velocity = 380.8 - 1200*0.016 = 361.6
- ... (giảm dần, sau đó âm = rơi xuống)

```rust
transform.translation.y += bird.velocity * time.delta_secs();
```
**Cập nhật vị trí:**
- `translation.y`: Vị trí Y của chim
- `+= velocity * delta_time`: Di chuyển theo vận tốc
- Công thức: `y = y + v*t`

```rust
// Clamp bird position
if transform.translation.y > WINDOW_HEIGHT / 2.0 - BIRD_SIZE / 2.0 {
    transform.translation.y = WINDOW_HEIGHT / 2.0 - BIRD_SIZE / 2.0;
    bird.velocity = 0.0;
}
```
**Giới hạn vị trí:**
- `WINDOW_HEIGHT / 2.0`: Giữa màn hình = 0, trên cùng = 300
- `- BIRD_SIZE / 2.0`: Trừ nửa kích thước chim
- Nếu chim vượt quá => Đặt về vị trí tối đa
- Đặt velocity = 0 (dừng bay lên)

---

## 7. SPAWN_PIPES - TẠO ỐNG MỚI

```rust
fn spawn_pipes(mut commands: Commands, time: Res<Time>, game_state: Res<GameState>) 
    if *game_state == GameState::Playing 
        static mut TIMER: f32 = 0.0;
        unsafe 
            TIMER += time.delta_secs();
```
**Timer tự tạo:**
- `static mut TIMER`: Biến static giữ giá trị giữa các lần gọi
- `unsafe`: Cần thiết khi dùng static mut
- `TIMER += delta_time`: Tích lũy thời gian

```rust
if TIMER >= 2.0 
    TIMER = 0.0;
```
**Mỗi 2 giây:**
- Khi timer đạt 2s
- Reset timer về 0

```rust
let mut rng = rand::thread_rng();
let gap_y = rng.gen_range(-150.0..150.0);
```
**Tạo vị trí ngẫu nhiên:**
- `thread_rng()`: Tạo random generator
- `gen_range(-150.0..150.0)`: Số ngẫu nhiên từ -150 đến 150
- `gap_y`: Vị trí trung tâm của khoảng trống

```rust
// Top pipe
commands.spawn((
    Pipe,
    Sprite {
        color: Color::srgb(0.0, 0.8, 0.0),
        custom_size: Some(Vec2::new(PIPE_WIDTH, WINDOW_HEIGHT)),
        ..default()
    },
    Transform::from_xyz(
        WINDOW_WIDTH / 2.0 + PIPE_WIDTH,
        gap_y + PIPE_GAP / 2.0 + WINDOW_HEIGHT / 2.0,
        0.0,
    ),
));
```
**Ống trên:**
- `Pipe`: Component đánh dấu
- `color`: Màu xanh lá
- `custom_size`: Rộng 80px, cao bằng màn hình
- Vị trí:
  - x = 400 + 80 = 480 (ngoài bên phải màn hình)
  - y = gap_y + 90 + 300 (phía trên khoảng trống)

```rust
// Bottom pipe
commands.spawn((
    Pipe,
    Sprite {
        color: Color::srgb(0.0, 0.8, 0.0),
        custom_size: Some(Vec2::new(PIPE_WIDTH, WINDOW_HEIGHT)),
        ..default()
    },
    Transform::from_xyz(
        WINDOW_WIDTH / 2.0 + PIPE_WIDTH,
        gap_y - PIPE_GAP / 2.0 - WINDOW_HEIGHT / 2.0,
        0.0,
    ),
));
```
**Ống dưới:**
- Tương tự ống trên
- y = gap_y - 90 - 300 (phía dưới khoảng trống)

**Minh họa:**
```
    [Ống trên]
        ████████
        ████████
        ████████
    
    <- 180px khoảng trống (gap_y ở giữa) ->
    
        ████████
        ████████
        ████████
    [Ống dưới]
```

---

## 8. PIPE_MOVEMENT - DI CHUYỂN ỐNG

```rust
fn pipe_movement(
    time: Res<Time>,
    mut commands: Commands,
    mut pipe_query: Query<(Entity, &mut Transform), With<Pipe>>,
    game_state: Res<GameState>,
    mut score: ResMut<Score>,
)
```
**Tham số:**
- `commands`: Để xóa entity
- `pipe_query`: Lấy Entity và Transform của tất cả ống
- `score`: Điểm số (có thể thay đổi - `ResMut`)

```rust
if *game_state == GameState::Playing 
    for (entity, mut transform) in pipe_query.iter_mut() 
        transform.translation.x -= PIPE_SPEED * time.delta_secs();
```
**Di chuyển sang trái:**
- `translation.x -= 200 * delta_time`
- Ống di chuyển 200 pixel/giây về phía trái

```rust
// Remove pipes that are off screen
if transform.translation.x < -WINDOW_WIDTH / 2.0 - PIPE_WIDTH {
    commands.entity(entity).despawn();
    score.0 += 1;
}
```
**Xóa ống ra khỏi màn hình:**
- Nếu x < -400 - 80 = -480 (hoàn toàn ra khỏi màn hình trái)
- `despawn()`: Xóa entity
- Tăng điểm 1 (mỗi ống qua được +1)

**Lưu ý:** Vì tạo 2 ống (trên+dưới) nên mỗi cặp +2 điểm, code sau chia 2

---

## 9. COLLISION_DETECTION - KIỂM TRA VA CHẠM

```rust
fn collision_detection(
    bird_query: Query<&Transform, With<Bird>>,
    pipe_query: Query<&Transform, With<Pipe>>,
    mut game_state: ResMut<GameState>,
    mut commands: Commands,
) 
```
**Tham số:**
- `bird_query`: Vị trí chim
- `pipe_query`: Vị trí tất cả ống
- `game_state`: Để chuyển sang GameOver

```rust
if *game_state == GameState::Playing 
    for bird_transform in bird_query.iter() 
        let bird_pos = bird_transform.translation;
```
**Lấy vị trí chim:**
- `translation`: Vec3 (x, y, z)

```rust
// Check ground collision
if bird_pos.y < -WINDOW_HEIGHT / 2.0 + BIRD_SIZE / 2.0 {
    *game_state = GameState::GameOver;
    spawn_game_over_text(&mut commands);
    return;
}
```
**Va chạm mặt đất:**
- Nếu y < -300 + 15 = -285
- Chim chạm đất dưới cùng
- Chuyển sang GameOver

```rust
// Check pipe collision
for pipe_transform in pipe_query.iter() {
    let pipe_pos = pipe_transform.translation;

    if (bird_pos.x + BIRD_SIZE / 2.0 > pipe_pos.x - PIPE_WIDTH / 2.0)
        && (bird_pos.x - BIRD_SIZE / 2.0 < pipe_pos.x + PIPE_WIDTH / 2.0)
        && (bird_pos.y + BIRD_SIZE / 2.0 > pipe_pos.y - WINDOW_HEIGHT / 2.0)
        && (bird_pos.y - BIRD_SIZE / 2.0 < pipe_pos.y + WINDOW_HEIGHT / 2.0)
```
**Phát hiện va chạm AABB (Axis-Aligned Bounding Box):**

Kiểm tra 4 điều kiện:
1. `bird_pos.x + 15 > pipe_pos.x - 40`: Cạnh phải chim > cạnh trái ống
2. `bird_pos.x - 15 < pipe_pos.x + 40`: Cạnh trái chim < cạnh phải ống
3. `bird_pos.y + 15 > pipe_pos.y - 300`: Cạnh trên chim > cạnh dưới ống
4. `bird_pos.y - 15 < pipe_pos.y + 300`: Cạnh dưới chim < cạnh trên ống

**Minh họa:**
```
     pipe_left          pipe_right
         |      [Ống]      |
         |      ████       |
         |      ████       |
    <----|---[🐦]---------|----> (va chạm!)
         |      ████       |
```

Nếu cả 4 điều kiện đều đúng => VA CHẠM!

```rust
{
    *game_state = GameState::GameOver;
    spawn_game_over_text(&mut commands);
    return;
}
```
**Xử lý khi va chạm:**
- Chuyển sang GameOver
- Hiển thị text "Game Over"
- `return`: Thoát hàm ngay

---

## 10. SPAWN_GAME_OVER_TEXT - HIỂN THỊ GAME OVER

```rust
fn spawn_game_over_text(commands: &mut Commands) {
    commands.spawn((
        GameOverText,
        Text::new("Game Over!\nPress R to Restart"),
        TextFont {
            font_size: 60.0,
            ..default()
        },
        TextColor(Color::srgb(1.0, 0.0, 0.0)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(250.0),
            left: Val::Px(150.0),
            ..default()
        },
    ));
}
```
**Tạo text "Game Over":**
- `Text`: 2 dòng (dùng `\n`)
- `font_size: 60`: Chữ to
- `TextColor`: Màu đỏ (1.0, 0.0, 0.0)
- `Node`: Vị trí giữa màn hình (250px từ trên, 150px từ trái)

---

## 11. UPDATE_SCORE_TEXT - CẬP NHẬT ĐIỂM

```rust
fn update_score_text(mut query: Query<&mut Text, With<ScoreText>>, score: Res<Score>) {
    for mut text in query.iter_mut() {
        **text = format!("Score: {}", score.0 / 2);
    }
}
```
**Giải thích:**
- `query`: Lấy Text có ScoreText component
- `**text`: Dereferencing 2 lần để sửa String
- `format!("Score: {}", score.0 / 2)`: Tạo string "Score: 5"
- `score.0 / 2`: Chia 2 vì mỗi cặp ống tạo 2 entity

**Ví dụ:**
- Qua 1 cặp ống => score.0 = 2 => Hiển thị "Score: 1"
- Qua 3 cặp ống => score.0 = 6 => Hiển thị "Score: 3"

---

## 12. RESTART_GAME - CHƠI LẠI

```rust
fn restart_game(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut game_state: ResMut<GameState>,
    mut score: ResMut<Score>,
    mut commands: Commands,
    bird_query: Query<Entity, With<Bird>>,
    pipe_query: Query<Entity, With<Pipe>>,
    game_over_query: Query<Entity, With<GameOverText>>,
) 
```
**Tham số:**
- `keyboard`: Kiểm tra phím R
- Các query để lấy entity cần xóa

```rust
if *game_state == GameState::GameOver && keyboard.just_pressed(KeyCode::KeyR) 
    // Reset game state
    *game_state = GameState::Playing;
    score.0 = 0;
```
**Reset trạng thái:**
- Kiểm tra GameOver + nhấn R
- Chuyển về Playing
- Reset điểm về 0

```rust
// Remove all pipes
for entity in pipe_query.iter() {
    commands.entity(entity).despawn();
}

// Remove game over text
for entity in game_over_query.iter() {
    commands.entity(entity).despawn();
}
```
**Xóa entity cũ:**
- Xóa tất cả ống
- Xóa text "Game Over"

```rust
// Reset bird
for entity in bird_query.iter() {
    commands.entity(entity).despawn();
}

commands.spawn((
    Bird { velocity: 0.0 },
    Sprite {
        color: Color::srgb(1.0, 0.8, 0.0),
        custom_size: Some(Vec2::new(BIRD_SIZE, BIRD_SIZE)),
        ..default()
    },
    Transform::from_xyz(-200.0, 0.0, 0.0),
));
```
**Tạo chim mới:**
- Xóa chim cũ
- Tạo chim mới ở vị trí ban đầu (-200, 0)
- Vận tốc = 0

---

## TỔNG KẾT: LUỒNG HOẠT ĐỘNG

### Khi game khởi động:
1. `main()`: Tạo App, cấu hình window, đăng ký systems
2. `setup()`: Tạo camera, chim, text điểm

### Mỗi frame (60 lần/giây):
1. `bird_input()`: Kiểm tra phím Space → Nhảy
2. `bird_movement()`: 
   - Áp dụng trọng lực (velocity giảm)
   - Cập nhật vị trí (y += velocity * delta)
3. `spawn_pipes()`: Mỗi 2s tạo cặp ống mới
4. `pipe_movement()`: Di chuyển ống sang trái, xóa ống ra khỏi màn hình
5. `collision_detection()`: Kiểm tra va chạm chim-ống, chim-đất
6. `update_score_text()`: Cập nhật điểm hiển thị
7. `restart_game()`: Kiểm tra phím R để chơi lại

### Khi GameOver:
- Dừng movement, spawn
- Hiển thị "Game Over"
- Chờ nhấn R để restart

---

## CÁC CÔNG THỨC VẬT LÝ

### Trọng lực và vận tốc:
```
v(t+Δt) = v(t) - g × Δt
Trong đó:
- v: vận tốc (pixel/s)
- g: trọng lực (1200 pixel/s²)
- Δt: delta time (thời gian giữa 2 frame)
```

### Vị trí:
```
y(t+Δt) = y(t) + v × Δt
```

### Ví dụ thực tế (60 FPS):
- Δt ≈ 0.0167s (1/60)
- Nhảy: v = 400 pixel/s
- Sau 0.0167s: v = 400 - 1200×0.0167 ≈ 380 pixel/s
- Sau 0.5s: v ≈ -200 pixel/s (đang rơi)

---

## KIẾN TRÚC ECS (Entity Component System)

### Entity:
- ID duy nhất của object trong game
- Ví dụ: Chim, ống, text

### Component:
- Dữ liệu gắn vào entity
- Ví dụ: `Bird`, `Transform`, `Sprite`

### System:
- Hàm xử lý logic
- Hoạt động trên các entity có component cụ thể
- Ví dụ: `bird_movement` chỉ xử lý entity có `Bird` và `Transform`

### Ưu điểm:
- Tách biệt dữ liệu và logic
- Dễ mở rộng
- Hiệu suất cao (cache-friendly)
- Dễ song song hóa

---

## MẸO TỐI ƯU VÀ MỞ RỘNG

### Cải thiện hiệu suất:
- Dùng `SpatialBundle` thay vì nhiều component riêng
- Batch rendering cho nhiều ống
- Object pooling cho ống (tái sử dụng thay vì tạo mới)

### Thêm tính năng:
- Animation cho chim (sprite sheet)
- Âm thanh (nhảy, va chạm, điểm)
- Background cuộn
- Hiệu ứng particles khi va chạm
- Lưu high score
- Nhiều độ khó (tốc độ ống, khoảng trống)

### Debug:
- Thêm `bevy_inspector_egui` để xem entity realtime
- Vẽ bounding box để kiểm tra collision
- Log vận tốc và vị trí

---

Hy vọng giải thích chi tiết này giúp bạn hiểu rõ từng phần của code! 🎮