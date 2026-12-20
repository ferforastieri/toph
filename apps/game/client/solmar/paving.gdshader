shader_type spatial;

uniform sampler2D limestone : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D relief : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D patina : source_color, filter_linear_mipmap;
uniform vec2 extent;
uniform vec2 origin;

float line(float distance_to_line, float width) {
	return 1.0 - smoothstep(width, width + 0.024, abs(distance_to_line));
}

void fragment() {
	vec2 p = UV * extent - origin;
	vec2 tile = p / 2.75;
	vec3 rock = texture(limestone, tile).rgb;
	float r = length(p);
	float a = atan(p.y, p.x);
	float trim = line(r-5.3,.24) + line(r-3.35,.14) + line(r-5.87,.03);
	float brass = line(r-5.62,.05) + line(r-3.63,.04);
	float diamond = line(abs(r-5.3)+abs(sin(a*24.))*.41,.13);
	float petal = line(r - 3.42 - pow(abs(cos(a*6.)), 3.)*1.5, .053);
	vec2 quay = (.5-abs(UV-.5))*extent;
	float edge = line(min(quay.x,quay.y)-2.,.4);
	float border = (line(abs(p.x)-4.7,.12) + line(abs(p.x)-5.14,.04)) * smoothstep(5.85,6.,r);
	border += line(abs(p.y)-4.7,.12)*smoothstep(5.85,6.,r);
	brass += line(r-8.5,.06) + line(r-8.9,.15);
	vec3 color = mix(rock, rock*vec3(.35,.62,.68), clamp(edge+trim+border+petal,0.,1.));
	ALBEDO = mix(color,rock*vec3(1.2,.92,.56),max(brass,diamond)) * texture(patina, UV).rgb;
	NORMAL_MAP = texture(relief, tile).rgb;
	NORMAL_MAP_DEPTH = .76;
	ROUGHNESS = .61 + .29 * rock.r;
}
