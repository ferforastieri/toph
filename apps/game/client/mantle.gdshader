shader_type spatial;
render_mode cull_disabled;
uniform sampler2D embroidery : source_color, filter_linear_mipmap;
uniform float pace = 0.;
uniform float breeze = 1.;

void vertex() {
	float hem = UV.y * UV.y;
	float wave = sin(7.0 * UV.y - TIME * (2. + 4. * pace) + UV.x * 4.);
	VERTEX.z -= hem * (pace * .56 + wave * .11 * breeze);
	VERTEX.x += hem * .07 * sin(TIME * 2.4 + UV.y) * breeze;
	VERTEX.y += hem * pace * .28;
}

void fragment() {
	vec3 cloth = texture(embroidery, UV).rgb;
	ALBEDO = cloth;
	EMISSION = cloth * .19;
	ROUGHNESS = .67;
}
