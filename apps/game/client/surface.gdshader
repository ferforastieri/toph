shader_type spatial;
render_mode cull_disabled;

uniform sampler2D atlas : filter_linear_mipmap, repeat_enable;
uniform vec4 channel;
uniform float detail;
uniform float metal;
uniform float frequency;
varying vec3 local_pos;
varying vec3 weights;

void vertex() {
	local_pos = VERTEX*frequency;
	vec3 w = pow(abs(NORMAL), vec3(4.));
	weights = w / max(.0001,w.x+w.y+w.z);
}

void fragment() {
	vec4 tile = texture(atlas,local_pos.zy)*weights.x
		+ texture(atlas,local_pos.xz)*weights.y
		+ texture(atlas,local_pos.xy)*weights.z;
	float height = dot(tile,channel)-.5;
	vec3 base = COLOR.rgb;
	float gilt = smoothstep(.12,.45,base.r-base.b)*smoothstep(.42,.89,base.g);
	float polish = max(metal,.56*gilt);
	ALBEDO = base*(1.+height*detail);
	METALLIC = polish;
	ROUGHNESS = clamp(.77-polish*.75-height*.32,.21,.97);
	if (!FRONT_FACING) {
		NORMAL = -NORMAL;
	}
	vec3 slope = vec3(dFdx(height),dFdy(height),0.);
	NORMAL = normalize(NORMAL-.48*detail*(slope-NORMAL*dot(slope,NORMAL)));
}
