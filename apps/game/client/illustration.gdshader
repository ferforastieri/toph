shader_type spatial;
render_mode cull_disabled;

uniform sampler2D portrait : source_color, filter_linear_mipmap, repeat_disable;
uniform bool face = false;

void fragment() {
	vec3 pigment = COLOR.rgb;
	if (face) pigment = texture(portrait, UV).rgb;
	float edge = 1. - clamp(dot(VIEW, NORMAL), 0., 1.);
	float ink = smoothstep(.68, .94, edge);
	ALBEDO = pigment * (1. - ink * (face ? .17 : .43)) * (face ? .72 : .81);
	ROUGHNESS = .88;
}

void light() {
	float diffuse = dot(NORMAL, LIGHT);
	float band = smoothstep(-.18,.05,diffuse);
	float sun = smoothstep(.49,.6,diffuse);
	float level = (.25 + .275 * band + .15 * sun) * (.41 + .59 * ATTENUATION);
	if (face) level = (.52 + .13 * band) * (.74 + .26 * ATTENUATION);
	DIFFUSE_LIGHT += LIGHT_COLOR * vec3(.93,.97,1.08) * (level / PI);
	if (!face) {
		float polished = smoothstep(.31,.73,max(ALBEDO.g,ALBEDO.b));
		float glint = smoothstep(.955,.977,dot(NORMAL,normalize(VIEW+LIGHT)));
		float edge = pow(1.-max(dot(NORMAL,VIEW),0.),3.);
		SPECULAR_LIGHT += LIGHT_COLOR * (polished * glint * .22 + edge * .11) * ATTENUATION / PI;
	}
}
