use std::error::Error;
use ocrs::{OcrEngine, OcrEngineParams};
use rten::Model;

pub fn load_ocr_engine() -> Result<OcrEngine, Box<dyn Error>> {
    let detection_model = Model::load_file("models/text-detection.onnx")?;
    let recognition_model = Model::load_file("models/text-recognition.onnx")?;
    let engine = OcrEngine::new(OcrEngineParams {
        detection_model: Some(detection_model),
        recognition_model: Some(recognition_model),
        ..Default::default()
    })?;
    Ok(engine)
}