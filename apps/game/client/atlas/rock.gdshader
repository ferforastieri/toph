shader_type spatial;
render_mode cull_disabled;

uniform sampler2D rock : source_color, repeat_enable, filter_linear_mipmap;
uniform bool volcanic;
uniform bool alpine;
varying vec3 point;
varying vec3 slope;

void vertex() {
	point = VERTEX;
	slope = NORMAL;
}

void fragment() {
	vec3 n = abs(normalize(slope));
	vec3 w = pow(n,vec3(4.));
	w /= max(dot(w,vec3(1.)),.001);
	vec3 p = point*.13;
	vec3 stone = texture(rock,p.zy).rgb*w.x + texture(rock,p.xz).rgb*w.y + texture(rock,p.xy).rgb*w.z;
	float drift = texture(rock,p.xz*.23+p.y*.12).r;
	float layers = sin(point.y*2.2+point.x*.57+point.z*.36+drift*9.);
	vec3 wall = (.11+stone*.67)*vec3(.82,.72,.64)*(.77+.42*drift+.12*layers);
	float shelf = smoothstep(.48,.96,n.y+stone.g*.42);
	if (volcanic) {
		float burnt = smoothstep(1.,26.,point.y+drift*6.);
		wall *= mix(vec3(.53,.62,.51),vec3(.42,.32,.31),burnt);
		EMISSION = vec3(.98,.14,.013)*smoothstep(29.,37.,point.y+drift*4.)*.35;
	} else if (alpine) {
		float snow = smoothstep(40.,61.,point.y+drift*38.+layers*3.);
		wall = mix(wall*vec3(.62,.74,.92),vec3(.78,.88,1.)*(.78+.35*stone),snow*(.27+.73*shelf));
	} else {
		wall *= mix(vec3(1.),vec3(.54,.89,.36),shelf*smoothstep(.17,.56,drift));
	}
	ALBEDO = wall;
	ROUGHNESS = .91;
}
