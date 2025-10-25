use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "transportsim".to_owned(),
        window_resizable: true,
        ..Default::default()
    }
}


const TARGET_FPS: f32 = 144.0;

#[macroquad::main(window_conf)]
async fn main() {
    
    let mut fpscounter = FpsCounter::new();
    let frame_time = 1.0 / TARGET_FPS;



    //objects dec
    let mut camera = Camera2D::from_display_rect(Rect::new(0.0, 0.0, screen_width(), screen_height()));
    let mut zoom_level: f32 = 1.0;
    let zoom_factor: f32 = 0.1;
    let speed = 300.0;

    camera.zoom = vec2(1.0 / screen_width(), -1.0 / screen_height());

    loop {
        let start = get_time();
        fpscounter.update();
        clear_background(WHITE);
        //code goes here

        
        // Move camera with arrow keys
        let dt = get_frame_time();
        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D){
            camera.target.x += speed * dt;
        }
        if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A){
            camera.target.x -= speed * dt;
        }
        if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W){
            camera.target.y += speed * dt;
        }
        if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S){
            camera.target.y -= speed * dt;
        }

        
        let mouse_screen = mouse_position();
        let mouse_world_before = camera.screen_to_world(mouse_screen.into());
        
        let (_x, scroll_y) = mouse_wheel();
        if scroll_y > 0.0 { //up
            zoom_level += zoom_factor;
        } else if scroll_y < 0.0 { //down
            zoom_level -= zoom_factor;
        }
        
        zoom_level = ( zoom_level.clamp(0.5, 5.0) * 100.0).round() / 100.0; // prevent over/under zoom
        camera.zoom = vec2(zoom_level / screen_width(), -zoom_level / screen_height());

        let mouse_world_after = camera.screen_to_world(mouse_screen.into());

        // Move camera so the world point under the cursor stays fixed
        let delta = mouse_world_before - mouse_world_after;
        camera.target += delta;

        set_camera(&camera);

        draw_rectangle(0.0, 0.0, 50.0, 50.0, BLUE);

        set_default_camera();
        draw_text(&format!("FPS capped at : {:?}", TARGET_FPS), 20.0, 20.0, 30.0, BLACK);
        draw_text(&format!("FPS : {:?}", fpscounter.fps), 20.0, 50.0, 30.0, BLACK);
        draw_text(&format!("zoom : {:?}", zoom_level), 20.0, 80.0, 30.0, BLACK);




        next_frame().await;


        // Busy wait until frame duration has passed
        while get_time() - start < frame_time.into() {}
    }
}

struct FpsCounter {
    last_time: f64,
    frames: u32,
    fps: u32,
}

impl FpsCounter {
    fn new() -> Self {
        Self {
            last_time: get_time(),
            frames: 0,
            fps: 0,
        }
    }

    // Call every frame
    fn update(&mut self) {
        self.frames += 1;
        let current_time = get_time();
        if current_time - self.last_time >= 1.0 {
            self.fps = self.frames;
            self.frames = 0;
            self.last_time = current_time;
        }
    }
}