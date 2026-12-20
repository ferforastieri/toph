shader_type spatial;
render_mode cull_disabled;

uniform sampler2D ripples : repeat_enable, filter_linear_mipmap;
uniform float scale = 1.;
void fragment() {
	vec2 p = UV * scale * vec2(.77,1.23);
	vec3 first = texture(ripples, p + vec2(TIME*.009, TIME*.013)).rgb;
	vec3 second = texture(ripples, p.yx * 2.3 - vec2(TIME*.016, 0.)).rgb;
	float glint = smoothstep(.64,.78, first.x*.55 + second.y*.45);
	float fresnel = pow(1. - max(0., dot(NORMAL, VIEW)), 4.);
	ALBEDO = mix(vec3(.008,.13,.14), vec3(.18,.27,.35), fresnel);
	EMISSION = vec3(.0,.029,.026) + glint*vec3(.63,.48,.24);
	NORMAL_MAP = mix(first,second,.4);
	NORMAL_MAP_DEPTH = .39;
	ROUGHNESS = .17;
	METALLIC = .29;
}
