// hello world
// use crossterm::event::{self, Event, KeyCode, KeyEventKind};
// use ratatui::{Frame, text::Text}; // 只导入需要的，去掉了 Stylize

// fn main() -> Result<(), Box<dyn std::error::Error>> {
//     // 初始化终端
//     let mut terminal = ratatui::init();
//     // 运行应用
//     let result = run_app(&mut terminal);
//     // 恢复终端
//     ratatui::restore();
//     result
// }

// fn run_app(
//     terminal: &mut ratatui::Terminal<impl ratatui::backend::Backend>,
// ) -> Result<(), Box<dyn std::error::Error>> {
//     loop {
//         // 绘制界面：不使用 ?，改用 expect 以避免生命周期问题
//         terminal.draw(draw).expect("failed to draw frame");

//         // 读取事件
//         if let Event::Key(key) = event::read()? {
//             // 只处理按下事件
//             if key.kind == KeyEventKind::Press {
//                 // 按 q 退出
//                 if key.code == KeyCode::Char('q') {
//                     break;
//                 }
//                 // 可以添加其他按键处理
//             }
//         }
//     }
//     Ok(())
// }

// fn draw(frame: &mut Frame) {
//     // 显示内容，带操作提示
//     let text = Text::raw("Hello World!\n\nPress 'q' to quit.");
//     frame.render_widget(text, frame.area());
// }

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    Frame,
    style::Color,
    widgets::canvas::{Canvas, Line},
};
use std::time::{Duration, Instant};

// 立方体顶点
const VERTICES: [(f64, f64, f64); 8] = [
    (-1.0, -1.0, -1.0),
    (1.0, -1.0, -1.0),
    (1.0, 1.0, -1.0),
    (-1.0, 1.0, -1.0),
    (-1.0, -1.0, 1.0),
    (1.0, -1.0, 1.0),
    (1.0, 1.0, 1.0),
    (-1.0, 1.0, 1.0),
];

// 立方体的边
const EDGES: [(usize, usize); 12] = [
    (0, 1),
    (1, 2),
    (2, 3),
    (3, 0), // 底面
    (4, 5),
    (5, 6),
    (6, 7),
    (7, 4), // 顶面
    (0, 4),
    (1, 5),
    (2, 6),
    (3, 7), // 垂直边
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut terminal = ratatui::init();
    let result = run_app(&mut terminal);
    ratatui::restore();
    result
}

fn run_app(
    terminal: &mut ratatui::Terminal<impl ratatui::backend::Backend>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut angle_x = 0.0;
    let mut angle_y = 0.0;
    let target_fps = 30;
    let frame_duration = Duration::from_secs_f64(1.0 / target_fps as f64);

    loop {
        let frame_start = Instant::now();

        // 绘制当前帧
        terminal
            .draw(|f| draw_cube(f, angle_x, angle_y))
            .expect("failed to draw frame");

        // 非阻塞检查按键
        while event::poll(Duration::from_millis(0))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') {
                    return Ok(());
                }
            }
        }

        // 更新旋转角度
        angle_x += 0.05;
        angle_y += 0.03;

        // 控制帧率
        let elapsed = frame_start.elapsed();
        if elapsed < frame_duration {
            std::thread::sleep(frame_duration - elapsed);
        }
    }
}

fn draw_cube(frame: &mut Frame, angle_x: f64, angle_y: f64) {
    let canvas = Canvas::default()
        .background_color(Color::Black)
        .paint(|ctx| {
            // 投影函数：旋转顶点并映射到 canvas 的逻辑坐标
            let project = |(x, y, z): (f64, f64, f64)| {
                let (x, y, _) = rotate_x(angle_x, (x, y, z));
                let (x, y, _) = rotate_y(angle_y, (x, y, z));
                let scale = 3.0; // 放大因子，使立方体大小适合逻辑范围 [-10,10]
                (x * scale, y * scale) // 返回逻辑坐标
            };

            // 计算所有顶点投影后的坐标
            let points: Vec<(f64, f64)> = VERTICES.iter().map(|&v| project(v)).collect();

            // 绘制每条边
            for &(i, j) in EDGES.iter() {
                let (x1, y1) = points[i];
                let (x2, y2) = points[j];
                ctx.draw(&Line {
                    x1,
                    y1,
                    x2,
                    y2,
                    color: Color::Green,
                });
            }
        })
        .x_bounds([-10.0, 10.0])
        .y_bounds([-10.0, 10.0])
        .marker(ratatui::symbols::Marker::Braille); // Braille 点阵让线条更连续

    frame.render_widget(canvas, frame.area());
}

// 绕 X 轴旋转
fn rotate_x(angle: f64, (x, y, z): (f64, f64, f64)) -> (f64, f64, f64) {
    let cos = angle.cos();
    let sin = angle.sin();
    (x, y * cos - z * sin, y * sin + z * cos)
}

// 绕 Y 轴旋转
fn rotate_y(angle: f64, (x, y, z): (f64, f64, f64)) -> (f64, f64, f64) {
    let cos = angle.cos();
    let sin = angle.sin();
    (x * cos + z * sin, y, -x * sin + z * cos)
}
