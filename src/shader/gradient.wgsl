fn stop_color(colors: array<vec4<f32>, 8>, index: i32) -> vec4<f32> {
    switch index {
        case 0: { return colors[0]; }
        case 1: { return colors[1]; }
        case 2: { return colors[2]; }
        case 3: { return colors[3]; }
        case 4: { return colors[4]; }
        case 5: { return colors[5]; }
        case 6: { return colors[6]; }
        default: { return colors[7]; }
    }
}

fn stop_offset(offsets: array<f32, 8>, index: i32) -> f32 {
    switch index {
        case 0: { return offsets[0]; }
        case 1: { return offsets[1]; }
        case 2: { return offsets[2]; }
        case 3: { return offsets[3]; }
        case 4: { return offsets[4]; }
        case 5: { return offsets[5]; }
        case 6: { return offsets[6]; }
        default: { return offsets[7]; }
    }
}
