shader_type spatial;
render_mode cull_disabled;

uniform sampler2D stone : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D relief : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D soil : source_color, repeat_enable, filter_linear_mipmap;
uniform sampler2D grain : source_color, repeat_enable, filter_linear_mipmap;
uniform sampler2D wear : filter_linear;
uniform vec3 tint : source_color;
uniform vec3 grass : source_color;
uniform bool town;
uniform bool timber;
uniform float rural;
uniform sampler2D plan : filter_linear, repeat_disable;
uniform int region;
uniform vec2 extent;
uniform float apron;

float shore(vec2 p, float outwards) {
	float a = atan(p.x,p.y);
	float wave = sin(a*7.+float(region))*6.+sin(a*13.)*4.+sin(a*31.)*2.;
	float span = 32.+wave-14.*smoothstep(.9,1.41,length(p*2./extent));
	float opening = smoothstep(6.,16.,min(abs(p.x),abs(p.y)));
	float hill = smoothstep(0.,.43,outwards/span)*(1.-smoothstep(.51,1.,outwards/span));
	float ridge = .65+.22*cos(a*27.)+.13*sin(a*62.+outwards*.25);
	float height = 12.;
	if (region==2 || region==8 || region==1) { height = 24.; }
	if (region==10 || region==11) { height = 5.; }
	if (region==13) { height = 9.; }
	return hill*height*ridge*opening-3.*smoothstep(.72,1.,outwards/span*opening+outwards*(1.-opening));
}

void vertex() {
	if (town) {
		vec2 p = (UV-.5)*(extent+2.*apron);
		UV = p/extent+.5;
		vec3 map = textureLod(plan,UV,0.).rgb;
		VERTEX.y += (map.g*255.-32.)*.125;
		vec2 overflow = abs(p)-extent*.5;
		float border = max(overflow.x,overflow.y);
		if (border>0.) { VERTEX.y = shore(p,border); }
		if (region!=3) {
			VERTEX.y = mix(VERTEX.y,-2.3,smoothstep(.77,.99,map.b));
		}
	}
}

float stripe(float x, float w) {
	return 1.0 - smoothstep(w, w + max(.025, fwidth(x)), abs(x));
}

void fragment() {
	vec2 p = town ? (UV-.5)*extent : UV;
	vec3 cobble = texture(stone,p/3.5).rgb;
	vec3 earth = texture(soil,p/5.).rgb;
	float blotch = texture(soil,p*.036).g + .65 * texture(grain,p*.19).r;
	float verge = abs(p.x);
	float edge = smoothstep(3.+blotch*1.3,5.6+blotch,verge);
	float mix_soil = mix(town ? .18 : .45,1.,rural);
	float paving = 1.-edge;
	float ice = 0.;
	vec3 color = cobble * tint * .77;
	vec3 field = (earth*.76 + .07) * grass * (.44+blotch*.61);
	color = mix(color,field,edge*mix_soil);
	float trim = stripe(verge-4.2,.14);
	float gold = stripe(verge-4.45,.034);
	color = mix(color,cobble*grass*.74,clamp(trim,0.,1.));
	color = mix(color,cobble*vec3(1.5,1.04,.42),clamp(gold,0.,1.));
	if (town) {
		vec3 mask = texture(plan,UV).rgb;
		if (region == 3 && mask.b>.81) { discard; }
		float path = smoothstep(.16,.86,mask.r+(blotch-.54)*.41);
		vec2 outside = abs(p)-extent*.5;
		float beyond = smoothstep(0.,4.,max(outside.x,outside.y));
		path *= 1.-beyond;
		float bank = smoothstep(.04,.42,mask.b);
		paving = path*(1.-rural);
		vec3 grit = texture(soil,p*.86).rgb;
		vec3 dirt = (grit*.44+earth*.25+.12)*tint;
		vec3 trail = mix(cobble*tint*.87,dirt,rural);
		vec3 wild = field*vec3(.74,.97,.71);
		if (region==0) {
			wild = mix(wild,cobble*.64,.43);
			trail = cobble*tint*.96;
			float radius = length(p);
			float rim = stripe(radius-18.,.36)+stripe(radius-13.,.29)+stripe(radius-5.,.32);
			trail *= mix(vec3(1.),vec3(.41,.68,.75),rim);
			if (radius<11.) {
				float star = abs(cos(atan(p.y,p.x)*8.));
				trail *= mix(vec3(.31,.52,.54),vec3(1.35,.9,.54),stripe(radius-4.-5.*pow(star,4.),.38));
			}
		} else if (region==2) {
			wild = (.38+earth*.42)*vec3(.64,.79,.98);
			trail = (.57+grit*.52)*vec3(.58,.54,.43);
			ice = bank*(1.-path);
			float frost = smoothstep(.51,.85,earth.b*.45+blotch*.48+grit.g*.24);
			float fissure = stripe(sin(p.x*.89+p.y*.36+earth.r*.37)+cos(p.y*.54+blotch*.25),.011);
			vec3 lake = mix(vec3(.047,.27,.39),vec3(.53,.76,.84),frost+.26*fissure);
			wild = mix(wild,lake,bank);
		} else if (region==5 || region==8) {
			vec2 tile = abs(fract(p/3.)-.5);
			float joint = stripe(max(tile.x,tile.y)-.5,.022);
			wild = earth*(region==5 ? vec3(.42,.54,.61) : vec3(.34,.19,.18));
			trail = (texture(grain,p/3.).rrr*.43+.15)*tint*(1.-.61*joint);
			vec3 glow = region==5 ? vec3(.014,.85,.51) : vec3(1.,.18,.014);
			EMISSION = glow*stripe(mask.r-.48,.1)*(region==5 ? .58 : .16);
		} else if (region==11) {
			paving = path;
			wild *= vec3(.63,.99,1.54);
			trail = cobble*vec3(.82,1.24,1.09);
			float ripple = sin(p.x*.97+sin(p.y*.86))+cos(p.y*1.6+sin(p.x*.76));
			EMISSION = vec3(.02,.21,.23)*pow(abs(ripple)*.5,6.);
		} else if (region==12 || region==13 || region==10) {
			vec3 sand = (grit*.27+earth*.21+.39)*tint;
			wild = mix(region==13 ? sand : wild,sand,smoothstep(.0,.78,.26+bank+.24*sin(p.y*.15)));
			trail = region==10 ? cobble*vec3(.64,.56,.47) : sand*.77;
		} else if (region==4) {
			wild = field*vec3(.54,1.45,.51);
			trail = dirt*vec3(1.1,.77,1.);
		}
		color = mix(wild,trail,path);
		if (region!=13 && region!=2) {
			color = mix(color,earth*mix(grass,vec3(.53,.41,.33),.56),beyond*.58);
		}
		if (mask.b>.51 && region!=2 && mask.r>.42) {
			paving = 0.;
			float h = (region==10 || region==3) ? p.y : p.x;
			color = texture(grain,p*vec2(.21,.47)).rgb*vec3(.86,.64,.43);
			color *= 1.-.53*stripe(fract(h*2.4)-.5,.018);
		}
		edge = 1.-path;
	}
	if (timber) {
		color = texture(grain,p*vec2(.21,.46)).rgb*vec3(.84,.66,.51);
		color *= 1.-.45*stripe(fract(p.y*2.5)-.5,.018);
		color *= 1.-.39*stripe(abs(p.x)-4.9,.16);
	}
	ALBEDO = color * (town ? texture(wear,clamp(UV,.0,1.)).r : 1.);
	NORMAL_MAP = texture(relief,p/3.5).rgb;
	NORMAL_MAP_DEPTH = timber ? .08 : mix(.036,.68 - edge*.41,paving);
	ROUGHNESS = mix(.76,.23,ice);
}
