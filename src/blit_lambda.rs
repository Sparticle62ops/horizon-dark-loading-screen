//! 1:1 of BlitLambda.java (@FunctionalInterface). The pipeline, x/y/z args
//! are the r/g/b channel deltas the callers pass; named as upstream.

pub trait BlitLambda {
    fn call(&mut self, pipeline: crate::seams::RenderPipelineRef, r: f32, g: f32, b: f32);
}
