// Lumen Lance beam pipeline fragment shader.
// Renders glowing additive-feel beam cores and translucent outer sheaths in world space.
// uv.x = distance across beam width (0..1, 0.5 = hot center), uv.y = intensity/brightness multiplier.
fn pipeline_fragment(input: PipelineInput) -> vec4<f32> {
  let center = 1.0 - abs(input.uv.x * 2.0 - 1.0);
  let core = pow(clamp(center, 0.0, 1.0), 1.6);
  let glow = (0.35 + 0.65 * core) * max(input.uv.y, 0.1);
  let rgb = input.color.rgb * glow + vec3<f32>(0.25, 0.25, 0.25) * pow(center, 4.0) * input.color.a;
  return vec4<f32>(rgb, clamp(input.color.a * (0.4 + 0.6 * core), 0.0, 1.0));
}
