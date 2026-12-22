shader_type spatial;
render_mode cull_disabled;
uniform sampler2D embroidery : source_color, filter_linear_mipmap;
uniform sampler2D crests : source_color, filter_linear_mipmap, repeat_disable;
uniform vec2 crest;
uniform vec3 silhouette;
uniform float pace = 0.;
uniform float breeze = 1.;
uniform vec3 dye : source_color = vec3(1.);
uniform vec3 cut = vec3(1.,1.,0.);

void vertex() {
	float hem = UV.y * UV.y;
	float seam = 1. - smoothstep(0., .38, UV.y);
	float edge = abs(UV.x * 2. - 1.);
	VERTEX.x *= (1. - .34 * seam) * mix(1., cut.y, UV.y);
	VERTEX.y -= (.075 + .07 * edge * edge) * seam;
	VERTEX.z -= (.06 + .065 * sin(UV.y * 6.)) * seam;
	float scallop = sin(9.42478 * UV.x);
	VERTEX.y += (1. - cut.x) * UV.y + cut.z * hem * scallop * scallop;
	VERTEX.x += silhouette.x * UV.y;
	VERTEX.y += hem*(silhouette.y*edge*edge + silhouette.z*(1.-edge));
	float wave = sin(7.0 * UV.y - TIME * (2. + 4. * pace) + UV.x * 4.);
	VERTEX.z -= hem * (pace * .56 + wave * .11 * breeze);
	VERTEX.x += hem * .07 * sin(TIME * 2.4 + UV.y) * breeze;
	VERTEX.y += hem * pace * .28;
}

void fragment() {
	vec3 cloth = texture(embroidery, UV).rgb;
	vec2 mark = (UV-vec2(.5,.485))*vec2(1.37,1.65)+.5;
	vec4 badge = texture(crests,(crest+clamp(mark,.01,.99))/3.);
	float inset = 1.-smoothstep(.162,.18,length(UV-vec2(.5,.485)));
	vec3 ground = mix(cloth, dye * (0.16 + length(cloth)), .71);
	ground = mix(ground,dye*.27+vec3(.018,.023,.03),inset);
	ALBEDO = mix(ground,badge.rgb,badge.a);
	EMISSION = ALBEDO * .13;
	ROUGHNESS = .67;
}
