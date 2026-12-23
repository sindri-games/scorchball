// One tiny fan per cell. A wave runs around the end stands, with a faster
// local celebration on the side that scored. Leave the turf and boards clear.
fn sprite_shader(input: SpriteShaderInput) -> vec4<f32> {
    let uv = input.local_uv;
    let side = select(-1.0, 1.0, uv.x > 0.5);
    let team = select(vec3<f32>(0.01,0.69,1.0), vec3<f32>(1.0,0.03,0.14), side > 0.0);
    let cheer = select(input.params.x, input.params.y, side > 0.0);
    let t = input.time;
    var rgb = input.color.rgb;
    let tour = input.params.z > 0.5;
    if tour {
        // Read one quadrant of the four-venue atlas with a small inset.
        let i = u32(input.params.z) - 1u;
        let corner = vec2<f32>(f32(i % 2u), f32(i / 2u));
        rgb = sample_sprite((corner + clamp(uv, vec2<f32>(0.004), vec2<f32>(0.996))) * 0.5).rgb;
    }
    let d = min(uv, 1.0-uv);
    var stands = d.y > 0.064 && d.y < 0.154 && d.x > 0.13;
    var end = d.x > 0.02 && d.x < 0.078 && d.y > 0.19;
    if tour {
        stands = d.x > 0.18 && d.x < 0.39 && ((uv.y > 0.112 && uv.y < 0.195) || (uv.y > 0.868 && uv.y < 0.949));
        end = d.x > 0.05 && d.x < 0.103 && d.y > 0.26 && d.y < 0.45;
    }
    if stands || end {
        let grid = uv * vec2<f32>(74.0, 24.0);
        let cell = floor(grid);
        let id = fract(sin(dot(cell,vec2<f32>(7.91,63.7)))*1042.5);
        let wave = pow(max(0.0,cos(uv.x*14.0-t*3.5)),5.0);
        let bounce = abs(sin(t*6.0+id*3.0));
        let lift = floor(1.0+bounce*(1.0+5.0*cheer)+wave*4.0);
        let xy = floor(fract(grid)*vec2<f32>(10.0,19.0));
        let x = abs(xy.x-4.5);
        let y = xy.y+lift;
        if id > 0.14 {
            let jersey = mix(team,vec3<f32>(0.05,0.04,0.27), id*0.85);
            if x < 3.0 && y >= 13.0 && y < 19.0 { rgb = jersey; }
            if x < 2.0 && y >= 9.0 && y < 13.0 { rgb = vec3<f32>(0.96,0.58,0.42)*(0.32+id*0.6); }
            if x < 2.0 && y >= 8.0 && y < 10.0 { rgb = vec3<f32>(0.01,0.014,0.08); }
            if x >= 3.0 && y >= 13.0-lift*0.55 && y <= 15.0 { rgb = jersey; }
            if x >= 3.0 && abs(y-(12.0-lift*0.55)) < 0.9 { rgb = vec3<f32>(0.95,0.69,0.49); }
        }
        let flash = max(0.0,1.0-fract(id*28.0+t*0.35)*24.0);
        if id < 0.09+cheer*0.18 {
            rgb += flash*vec3<f32>(1.6,1.9,2.0)*max(0.0,1.0-length(xy-vec2<f32>(5.0,10.0))*0.22);
        }
        rgb += team*cheer*0.26;
    }
    return vec4<f32>(rgb,input.color.a);
}
