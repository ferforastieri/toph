shader_type sky;

uniform sampler2D panorama : source_color, filter_linear, repeat_enable;
uniform float night;
uniform float sea;

float noise(vec2 p) {
	vec3 p3 = fract(p.xyx * .1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}

void sky() {
	vec3 base = texture(panorama, SKY_COORDS).rgb;
	vec2 grid = SKY_COORDS * vec2(490.,245.);
	vec2 cell = floor(grid);
	float spark = 1. - smoothstep(.01,.22,length(fract(grid)-.5));
	float stars = spark * step(.905,noise(cell)) * smoothstep(.03,.29,EYEDIR.y);
	vec3 firmament = vec3(.026,.067,.17) + base*vec3(.03,.08,.20);
	COLOR = mix(base,firmament+stars*vec3(.9,.95,1.),night);
	vec3 surface = vec3(.015,.45,.54) + base.g * vec3(.14,.38,.46);
	COLOR = mix(COLOR,surface*max(.23,EYEDIR.y+.47),sea);
}
