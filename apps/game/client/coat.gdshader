shader_type spatial;
render_mode cull_disabled;

uniform sampler2D fibers : filter_linear_mipmap, repeat_enable;
uniform bool fringe;

void fragment() {
	vec4 fiber = texture(fibers, UV, -.65);
	float strand = fiber.r - .5;
	if (fringe) {
		if (fiber.a < .52) discard;
		strand *= .65;
	} else {
		// A second angle breaks up the stretched grain around the muzzle.
		strand = .61 * strand + .49 * (texture(fibers, UV2, -.4).r - .5);
		if (!FRONT_FACING) NORMAL = -NORMAL;
	}
	ALBEDO = COLOR.rgb * clamp(1. + strand * .97,.49,1.51);
	ROUGHNESS = .84 - .22 * strand;
	SPECULAR = .17;
	RIM = .17;
	RIM_TINT = .76;
}
