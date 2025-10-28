fn main() {
    // Define the ratio for the frame rate, for example 30,000/1001
    let numerator = 30_000;
    let denominator = 1_001;

    // Calculate FPS as a floating point number
    let fps_float = numerator as f32 / denominator as f32;

    // Number of frames we want to seek
    let frames_to_seek = 0..3_000_000u64;

    let differences = frames_to_seek.map(|frame| {
        // Calculate time using floating point FPS
        let time_in_sec_float = frame as f32 / fps_float;

        // Calculate time using integer math with the ratio
        let time_in_sec_ratio = (frame * denominator) as f32 / numerator as f32;
        (frame, (time_in_sec_float - time_in_sec_ratio).abs())
    });

    let max_difference = differences.max_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    let frame_percentage = max_difference.map(|(frame, diff)| (frame, diff / (1.0 / fps_float)));

    println!(
        "Max difference between float and ratio math: {:?}",
        max_difference
    );
    println!("Frame percentage: {:?}", frame_percentage);
}
