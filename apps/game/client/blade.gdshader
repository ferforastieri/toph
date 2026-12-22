shader_type spatial;
render_mode cull_disabled;

uniform sampler2D temper : filter_linear_mipmap, repeat_disable;

void fragment() {
	vec3 finish = texture(temper, UV).rgb;
	ALBEDO = COLOR.rgb * (.73 + .68 * finish.b);
	METALLIC = .67;
	ROUGHNESS = clamp(finish.b, .23, .68);
	if (!FRONT_FACING) NORMAL = -NORMAL;
	NORMAL_MAP = vec3(finish.rg,1.);
	NORMAL_MAP_DEPTH = .62;
}
