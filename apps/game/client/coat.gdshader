shader_type spatial;
render_mode cull_disabled;

uniform sampler2D fibers : filter_linear_mipmap, repeat_enable;
uniform bool fringe;

void fragment() {
	vec4 fiber = texture(fibers, UV);
	if (fringe && fiber.a < .34) {
		discard;
	}
	ALBEDO = COLOR.rgb * (.47 + 1.04 * fiber.r);
	ROUGHNESS = .85;
	SPECULAR = .17;
	if (!fringe && !FRONT_FACING) NORMAL = -NORMAL;
}
