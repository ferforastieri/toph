shader_type spatial;
render_mode cull_disabled, depth_draw_never;

uniform sampler2D waves : repeat_enable, filter_linear_mipmap;

void fragment() {
	vec3 ripple = texture(waves, vec2(UV.x*.42, UV.y*.69 - TIME*.72)).rgb;
	float edge = pow(1.0-abs(dot(VIEW,NORMAL)),2.);
	float sparkle = smoothstep(.58,.76,ripple.x);
	ALBEDO = vec3(.32,.62,.68);
	EMISSION = vec3(.11,.23,.24) + vec3(.64,.72,.76)*sparkle;
	ALPHA = .25 + edge*.38 + sparkle*.34;
	ROUGHNESS = .14;
}
