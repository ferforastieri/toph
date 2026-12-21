shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never;
uniform sampler2D flow : repeat_enable;
uniform bool rainbow;
void fragment() {
	if (rainbow) {
		float r = length((UV-vec2(.5,1.))*vec2(2.,1.));
		ALBEDO = .54 + .44*cos(6.283*(vec3(.0,.33,.66)+(r-.92)*4.1));
		ALPHA = .6*smoothstep(.72,.77,r)*(1.-smoothstep(.89,.95,r))*(1.-smoothstep(.66,.99,UV.y));
	} else {
		float mist = texture(flow,UV*vec2(1.,.47)-vec2(0.,TIME*.38)).r;
		ALBEDO = mix(vec3(.16,.64,.81),vec3(1.),mist+smoothstep(.82,1.,UV.y));
		ALPHA = (.66+.34*mist)*smoothstep(0.,.08,UV.y)*(1.-smoothstep(.26,.55,abs(UV.x-.5)));
	}
}
