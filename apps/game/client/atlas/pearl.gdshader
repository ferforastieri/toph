shader_type spatial;

void fragment() {
	vec3 n = normalize(NORMAL);
	float tilt = clamp(dot(n,VIEW),0.,1.);
	float opal = .5+.5*sin(tilt*10.+n.y*3.);
	vec3 tint = mix(vec3(.82,.53,.67),vec3(.42,.84,.89),opal);
	vec3 nacre = mix(tint,vec3(.94,.87,.76),tilt);
	ALBEDO = nacre;
	ROUGHNESS = .18;
	SPECULAR = .74;
	float glint = pow(max(0.,dot(n,normalize(vec3(-.38,.48,.86)))),94.);
	EMISSION = nacre*(.21+.53*pow(1.-tilt,2.)) + vec3(1.,.94,.83)*glint*2.;
}
