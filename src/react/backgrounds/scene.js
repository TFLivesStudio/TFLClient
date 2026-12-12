/* Eldervale 4.1 — continuous atmosphere, pixel-grid wind and coherent reflections. */
const W = 480,
	H = 270,
	SHORE = 145,
	ISLAND = 184;
const clamp = (x, a = 0, b = 1) => Math.max(a, Math.min(b, x));
const lerp = (a, b, t) => a + (b - a) * t;
const smooth = (x) => {
	x = clamp(x);
	return x * x * (3 - 2 * x);
};
const rgb = (s) => [
	parseInt(s.slice(1, 3), 16),
	parseInt(s.slice(3, 5), 16),
	parseInt(s.slice(5, 7), 16)
];
const mix = (a, b, t) =>
	`rgb(${rgb(a)
		.map((v, i) => Math.round(lerp(v, rgb(b)[i], t)))
		.join(',')})`;
const mod = (x, m) => ((x % m) + m) % m;
const palette = {
	// Each entry: night, twilight, daylight. Colors are selected as clusters, not noise.
	m0: ['#3d385a', '#af789a', '#91acc2'],
	m1: ['#625477', '#e2a6aa', '#c4d6db'],
	m2: ['#292f4e', '#875d88', '#6f93ad'],
	m3: ['#93819a', '#ffe0bc', '#f1f1df'],
	m4: ['#4b4669', '#ad799c', '#9bb8ca'],
	m5: ['#514c6f', '#ca8d9d', '#aec9ce'],
	h0: ['#283b50', '#88738d', '#689d9a'],
	h1: ['#3c5065', '#a88a98', '#8ab9ad'],
	h2: ['#546079', '#c09ba0', '#afd1b5'],
	f0: ['#23434b', '#536b70', '#457e75'],
	f1: ['#31575b', '#72847b', '#689f88'],
	f2: ['#416d68', '#98a28a', '#95c6a3'],
	p0: ['#152f3a', '#354c56', '#276657'],
	p1: ['#275250', '#537a6a', '#4b9473'],
	p2: ['#3a7262', '#8b9d75', '#83b778'],
	p3: ['#629681', '#c4b47d', '#c6d88c'],
	rock0: ['#263247', '#57495e', '#526e78'],
	rock1: ['#3c4d62', '#826879', '#809e9f'],
	rock2: ['#596e7d', '#b28b8b', '#b2c4b7'],
	rock3: ['#84919d', '#e2baa2', '#e0dbbd'],
	grass0: ['#142c35', '#3c404b', '#285a44'],
	grass1: ['#254b48', '#64694f', '#4d8952'],
	grass2: ['#3e7161', '#999359', '#84b864'],
	grass3: ['#6e9c79', '#cbbb77', '#c1da87'],
	stone0: ['#38364f', '#6d516b', '#777b91'],
	stone1: ['#625b76', '#b18787', '#bdb4af'],
	stone2: ['#9a8295', '#e0b5a3', '#e7d3b8'],
	stone3: ['#c4a7b3', '#ffe1bc', '#fff0cd'],
	roof0: ['#272c52', '#523d70', '#3b547d'],
	roof1: ['#44496f', '#805b91', '#557aa1'],
	roof2: ['#6b668e', '#b78cac', '#86a9c3'],
	roof3: ['#a290b6', '#f3c3b0', '#c0d5d6'],
	dark: ['#222637', '#493c48', '#414e58'],
	window: ['#ffcb79', '#ffca7d', '#506778'],
	windowHi: ['#fff1b2', '#ffe2a1', '#9cb1b0'],
	flag: ['#bd7981', '#d98b83', '#ad5262'],
	bark0: ['#172529', '#3e3736', '#394c39'],
	bark1: ['#39443b', '#70564b', '#786b4b'],
	bark2: ['#5b5a43', '#9a7654', '#a18b60'],
	leaf0: ['#142e3a', '#394752', '#285a49'],
	leaf1: ['#234a49', '#5f785f', '#4b8a57'],
	leaf2: ['#397263', '#929d70', '#80b76e'],
	leaf3: ['#6c9c80', '#c3b77e', '#b5d887'],
	leaf4: ['#a0bd90', '#edcc90', '#e1e9a4'],
	path0: ['#514853', '#8b6c63', '#a79778'],
	path1: ['#79666a', '#bf9279', '#d5bc92'],
	path2: ['#9a817a', '#dfb194', '#ead3a7'],
	bloom0: ['#453453', '#7c4b68', '#984f74'],
	bloom1: ['#754e78', '#ba7188', '#cc7294'],
	bloom2: ['#b17caa', '#efa3b0', '#ef9cb1'],
	bloom3: ['#e5b0c9', '#ffd2c1', '#ffdbcd'],
	magic: ['#8cddd8', '#83cfcb', '#4b999d'],
	glass: ['#7666ad', '#b890aa', '#6d9cba'],
	flower: ['#b99b9f', '#e7a9a6', '#f1c3b4'],
	gold: ['#eacb91', '#f6d08b', '#f8d88b'],
	boat: ['#684d48', '#9b6c55', '#a17348'],
	sail: ['#d7b6ac', '#f6c7a2', '#f0e1be']
};
const keys = Object.keys(palette),
	palRGB = keys.map((k) => palette[k].map(rgb));
const colors = new Map(keys.map((k, i) => [k, `rgb(${i + 1},0,0)`]));
function canvas(w = W, h = H) {
	let c = document.createElement('canvas');
	c.width = w;
	c.height = h;
	let g = c.getContext('2d', { willReadFrequently: true });
	g.imageSmoothingEnabled = false;
	return { c, g };
}
function r(g, x, y, w, h, k) {
	g.fillStyle = colors.get(k) || k;
	g.fillRect(Math.round(x), Math.round(y), Math.max(0, Math.round(w)), Math.max(0, Math.round(h)));
}
// Pixel-centre scan conversion. No subpixel antialiasing or scattered texture.
function p(g, pts, k) {
	g.fillStyle = colors.get(k) || k;
	let min = Math.floor(Math.min(...pts.map((q) => q[1]))),
		max = Math.ceil(Math.max(...pts.map((q) => q[1])));
	for (let y = min; y < max; y++) {
		let xs = [];
		for (let i = 0, j = pts.length - 1; i < pts.length; j = i++) {
			let [a, b] = pts[i],
				[d, e] = pts[j];
			if (b > y + 0.5 != e > y + 0.5) xs.push(a + ((y + 0.5 - b) * (d - a)) / (e - b));
		}
		xs.sort((a, b) => a - b);
		for (let i = 0; i + 1 < xs.length; i += 2) {
			let x = Math.ceil(xs[i] - 0.5);
			g.fillRect(x, y, Math.ceil(xs[i + 1] - 0.5) - x, 1);
		}
	}
}
function disk(g, x, y, rad, k) {
	for (let j = -rad; j <= rad; j++) {
		let a = Math.floor(Math.sqrt(rad * rad - j * j));
		r(g, x - a, y + j, a * 2 + 1, 1, k);
	}
}
function shape(g, points, k, x = 0, y = 0, s = 1, flip = 1) {
	p(
		g,
		points.map(([a, b]) => [x + a * s * flip, y + b * s]),
		k
	);
}
function indexed(draw) {
	const l = canvas();
	draw(l.g);
	let src = l.g.getImageData(0, 0, W, H).data;
	let ids = new Uint8Array(W * H);
	for (let i = 0; i < ids.length; i++) ids[i] = src[i * 4 + 3] ? src[i * 4] : 0;
	return { ...l, ids, output: l.g.createImageData(W, H) };
}
function recolor(l, table) {
	let a = l.output.data;
	for (let i = 0; i < l.ids.length; i++) {
		let k = l.ids[i],
			o = i * 4;
		if (!k) {
			a[o + 3] = 0;
			continue;
		}
		let c = table[k - 1];
		a[o] = c[0];
		a[o + 1] = c[1];
		a[o + 2] = c[2];
		a[o + 3] = 255;
	}
	l.g.putImageData(l.output, 0, 0);
}
function pine(g, x, y, h, variant = 0, far = false) {
	let s = h / 32,
		flip = variant % 2 ? -1 : 1;
	let a = far ? 'f0' : 'p0',
		b = far ? 'f1' : 'p1',
		c = far ? 'f2' : 'p2';
	const q = (pts, k) => shape(g, pts, k, x, y, s, flip);
	q(
		[
			[-1, 0],
			[-1, -6],
			[-5, -5],
			[-5, -7],
			[-10, -6],
			[-8, -10],
			[-6, -12],
			[-9, -11],
			[-5, -16],
			[-3, -20],
			[-6, -19],
			[-2, -25],
			[0, -32],
			[2, -25],
			[5, -20],
			[3, -20],
			[7, -15],
			[5, -14],
			[10, -8],
			[7, -8],
			[11, -5],
			[5, -5],
			[4, -7],
			[1, -5],
			[1, 0]
		],
		a
	);
	q(
		[
			[0, -30],
			[-2, -24],
			[-5, -20],
			[-2, -21],
			[-3, -16],
			[-7, -12],
			[-3, -13],
			[-5, -9],
			[-8, -7],
			[-2, -9],
			[0, -6],
			[1, -13],
			[-1, -16],
			[1, -20]
		],
		b
	);
	if (h >= 20)
		q(
			[
				[-1, -25],
				[-3, -20],
				[-1, -21],
				[-2, -16],
				[-5, -13],
				[-2, -14],
				[-4, -10],
				[-1, -11]
			],
			c
		);
}
function farLandscape(g) {
	p(
		g,
		[
			[-5, 112],
			[16, 102],
			[31, 92],
			[43, 86],
			[57, 67],
			[62, 68],
			[72, 48],
			[79, 45],
			[84, 53],
			[91, 61],
			[102, 82],
			[114, 93],
			[126, 85],
			[138, 66],
			[150, 52],
			[155, 53],
			[165, 68],
			[181, 88],
			[193, 97],
			[209, 78],
			[223, 58],
			[230, 38],
			[237, 34],
			[243, 49],
			[250, 58],
			[260, 77],
			[269, 87],
			[280, 79],
			[290, 66],
			[299, 70],
			[311, 87],
			[324, 98],
			[346, 83],
			[363, 59],
			[373, 50],
			[380, 57],
			[391, 77],
			[405, 90],
			[414, 88],
			[425, 68],
			[436, 61],
			[445, 69],
			[458, 91],
			[480, 103],
			[480, 145],
			[0, 145]
		],
		'm0'
	);
	// Mountain facets: stepped ridges, asymmetrical snowfields and rock strata.
	for (const [x, y] of [
		[79, 45],
		[155, 53],
		[237, 34],
		[373, 50],
		[436, 61]
	]) {
		shape(
			g,
			[
				[0, 0],
				[-5, 7],
				[-10, 17],
				[-17, 21],
				[-20, 30],
				[-33, 40],
				[-29, 47],
				[-13, 35],
				[-9, 38],
				[-1, 24],
				[5, 18],
				[2, 10]
			],
			'm1',
			x,
			y
		);
		shape(
			g,
			[
				[0, 0],
				[6, 10],
				[14, 25],
				[25, 44],
				[39, 57],
				[18, 51],
				[12, 42],
				[6, 43],
				[-2, 24],
				[5, 18],
				[2, 10]
			],
			'm2',
			x,
			y
		);
		shape(
			g,
			[
				[0, 0],
				[-5, 8],
				[-9, 18],
				[-15, 23],
				[-9, 22],
				[-5, 16],
				[-1, 14],
				[2, 8]
			],
			'm3',
			x,
			y
		);
		shape(
			g,
			[
				[1, 20],
				[6, 26],
				[8, 36],
				[17, 43],
				[14, 37],
				[10, 28]
			],
			'm4',
			x,
			y
		);
		shape(
			g,
			[
				[-16, 33],
				[-8, 29],
				[-12, 37],
				[-23, 42],
				[-19, 39]
			],
			'm5',
			x,
			y
		);
	}
	// Individual ridge details give each summit its own geology.
	const ridges = [
		[
			[52, 82],
			[65, 69],
			[71, 57],
			[75, 54],
			[70, 73],
			[62, 80],
			[58, 91]
		],
		[
			[90, 66],
			[93, 73],
			[103, 85],
			[110, 89],
			[100, 87],
			[94, 78]
		],
		[
			[134, 79],
			[145, 66],
			[151, 59],
			[149, 72],
			[141, 82],
			[137, 91]
		],
		[
			[204, 84],
			[218, 67],
			[228, 48],
			[230, 51],
			[225, 66],
			[217, 75],
			[213, 90]
		],
		[
			[243, 54],
			[249, 63],
			[255, 78],
			[265, 89],
			[257, 84],
			[250, 71]
		],
		[
			[346, 83],
			[358, 72],
			[369, 56],
			[371, 59],
			[364, 76],
			[354, 86]
		],
		[
			[422, 79],
			[432, 67],
			[436, 64],
			[431, 76],
			[427, 83]
		]
	];
	for (const q of ridges) p(g, q, 'm5');
	for (const q of [
		[
			[65, 67],
			[72, 55],
			[79, 45],
			[81, 51],
			[76, 57],
			[73, 65],
			[67, 65]
		],
		[
			[145, 68],
			[155, 53],
			[158, 59],
			[153, 62],
			[150, 69]
		],
		[
			[222, 60],
			[230, 38],
			[237, 34],
			[241, 44],
			[236, 47],
			[233, 56],
			[228, 55]
		],
		[
			[361, 65],
			[373, 50],
			[377, 55],
			[371, 61],
			[369, 66]
		],
		[
			[429, 72],
			[436, 61],
			[440, 68],
			[435, 70]
		]
	])
		p(g, q, 'm3');
	p(
		g,
		[
			[0, 111],
			[23, 98],
			[38, 104],
			[57, 94],
			[68, 94],
			[81, 108],
			[105, 117],
			[128, 102],
			[142, 96],
			[155, 105],
			[180, 112],
			[201, 102],
			[218, 93],
			[234, 99],
			[250, 114],
			[271, 109],
			[293, 94],
			[308, 99],
			[330, 111],
			[347, 106],
			[365, 113],
			[389, 98],
			[407, 101],
			[430, 115],
			[456, 103],
			[480, 112],
			[480, 145],
			[0, 145]
		],
		'h0'
	);
	p(
		g,
		[
			[0, 111],
			[23, 98],
			[38, 104],
			[21, 103],
			[10, 113],
			[34, 119],
			[68, 94],
			[81, 108],
			[70, 104],
			[57, 116],
			[95, 125],
			[128, 102],
			[142, 96],
			[136, 108],
			[122, 119],
			[150, 125],
			[180, 112],
			[201, 102],
			[218, 93],
			[210, 107],
			[196, 120],
			[235, 128],
			[271, 109],
			[293, 94],
			[285, 109],
			[276, 120],
			[309, 125],
			[347, 106],
			[365, 113],
			[350, 112],
			[337, 124],
			[389, 98],
			[407, 101],
			[396, 108],
			[380, 123],
			[430, 115],
			[456, 103],
			[448, 115],
			[480, 122],
			[480, 145],
			[0, 145]
		],
		'h1'
	);
	// Groups of trees follow a designed shoreline, not random individual specks.
	const hills = [
		[0, 132],
		[25, 130],
		[48, 136],
		[67, 134],
		[93, 139],
		[120, 137],
		[147, 132],
		[169, 136],
		[196, 139],
		[220, 132],
		[247, 138],
		[266, 135],
		[293, 140],
		[322, 133],
		[350, 135],
		[376, 139],
		[404, 133],
		[429, 134],
		[455, 137],
		[480, 130]
	];
	for (let i = 0; i < hills.length - 1; i++) {
		let [a, b] = hills[i],
			[x, y] = hills[i + 1];
		for (let j = 0; j < 5; j++) {
			let u = j / 5,
				xx = lerp(a, x, u),
				yy = lerp(b, y, u);
			pine(g, xx, yy, [15, 24, 18, 30, 20][(i * 3 + j) % 5], i + j, true);
		}
	}
	p(
		g,
		[
			[0, 139],
			[24, 138],
			[45, 142],
			[70, 140],
			[96, 143],
			[127, 141],
			[150, 138],
			[171, 141],
			[194, 144],
			[220, 139],
			[244, 142],
			[266, 140],
			[288, 144],
			[315, 139],
			[342, 141],
			[366, 143],
			[389, 140],
			[416, 138],
			[445, 143],
			[480, 139],
			[480, 145],
			[0, 145]
		],
		'f0'
	);
	const shoreTrees = [
		[5, 141, 24],
		[15, 141, 18],
		[26, 141, 28],
		[40, 143, 16],
		[54, 144, 24],
		[72, 143, 16],
		[89, 144, 18],
		[114, 143, 18],
		[127, 143, 25],
		[139, 142, 18],
		[155, 141, 32],
		[169, 143, 21],
		[183, 144, 17],
		[204, 144, 21],
		[217, 142, 27],
		[229, 143, 17],
		[251, 143, 22],
		[266, 143, 16],
		[279, 144, 24],
		[300, 144, 18],
		[314, 142, 26],
		[329, 143, 17],
		[348, 144, 19],
		[368, 143, 24],
		[390, 141, 27],
		[405, 141, 17],
		[422, 144, 22],
		[439, 144, 30],
		[456, 143, 18],
		[471, 141, 29]
	];
	for (const [x, y, h] of shoreTrees) pine(g, x, y, h, x);
	r(g, 0, 144, 480, 1, 'f2');
}
function litWindow(g, x, y, w = 3, h = 7) {
	p(
		g,
		[
			[x - 1, y + h],
			[x - 1, y + 2],
			[x + 1, y],
			[x + w - 1, y],
			[x + w + 1, y + 2],
			[x + w + 1, y + h]
		],
		'dark'
	);
	r(g, x, y + 2, w, h - 2, 'window');
	r(g, x, y + 2, 1, h - 3, 'windowHi');
	r(g, x - 1, y + h, w + 2, 1, 'stone2');
}
function tower(g, x, y, w, h, roofH, flag = false) {
	let b = y + h,
		mid = x + Math.floor(w / 2);
	r(g, x - 1, y, w + 2, h, 'dark');
	r(g, x, y, w, h, 'stone1');
	r(g, x + w - 5, y, 5, h, 'stone0');
	r(g, x + 1, y + 2, 2, h - 2, 'stone2');
	// Deliberate masonry courses: paired bricks and irregular missing joints.
	for (let yy = y + 5, j = 0; yy < b - 2; yy += 5, j++) {
		let a = x + 3 + (j % 3) * 2;
		r(g, a, yy, Math.min(6, w - 7), 1, 'stone0');
		r(g, a, yy + 1, 3, 1, 'stone2');
		if (w > 17) {
			r(g, x + w - 10, yy + 2, 4, 1, 'stone0');
			r(g, x + w - 9, yy + 3, 3, 1, 'stone1');
		}
	}
	for (let yy = y + 9; yy < b - 4; yy += 17) litWindow(g, mid - 1, yy, 2, 6);
	r(g, x - 3, y - 2, w + 6, 3, 'stone2');
	r(g, x - 2, y + 1, w + 4, 1, 'stone0');
	r(g, x - 2, y - 2, w + 2, 1, 'stone3');
	for (let a = x + 2; a < x + w - 2; a += 4) r(g, a, y + 2, 2, 2, 'stone0');
	r(g, x + 1, b - 4, w - 2, 2, 'stone2');
	r(g, x, b - 2, w, 1, 'stone0');
	let peak = y - roofH;
	p(
		g,
		[
			[x - 4, y - 2],
			[x - 3, y - 5],
			[mid - 4, peak + 7],
			[mid - 2, peak + 3],
			[mid, peak],
			[mid + 3, peak + 6],
			[x + w + 3, y - 5],
			[x + w + 4, y - 2]
		],
		'roof0'
	);
	p(
		g,
		[
			[x - 2, y - 3],
			[mid, peak + 2],
			[mid + 1, y - 3]
		],
		'roof1'
	);
	p(
		g,
		[
			[mid, peak + 2],
			[mid - 2, peak + 8],
			[x + 1, y - 5],
			[x - 2, y - 3],
			[x + 2, y - 3],
			[mid + 2, peak + 8]
		],
		'roof2'
	);
	for (let yy = peak + 8, j = 0; yy < y - 4; yy += 5, j++) {
		let a = Math.max(1, Math.floor(((yy - peak) / roofH) * (w / 2 + 2)));
		r(g, mid - a + 1, yy, Math.max(1, a - 2), 1, 'roof2');
		if (j % 2 === 1) r(g, mid + 2, yy, a - 1, 1, 'roof1');
	}
	r(g, mid, peak - 3, 1, 4, 'gold');
	r(g, mid - 1, peak - 2, 3, 1, 'gold');
	if (flag) {
		r(g, mid, peak - 9, 1, 8, 'stone2');
	}
}
function island(g) {
	// Shoreline at y=184. Every reflected pixel uses this same waterline.
	p(
		g,
		[
			[300, 151],
			[310, 144],
			[326, 141],
			[343, 143],
			[361, 139],
			[379, 142],
			[396, 137],
			[414, 139],
			[433, 145],
			[451, 150],
			[465, 160],
			[480, 169],
			[480, 184],
			[316, 184],
			[311, 178],
			[307, 169]
		],
		'rock0'
	);
	p(
		g,
		[
			[302, 151],
			[310, 144],
			[326, 141],
			[343, 143],
			[361, 139],
			[379, 142],
			[396, 137],
			[414, 139],
			[433, 145],
			[451, 150],
			[465, 160],
			[480, 169],
			[480, 173],
			[464, 168],
			[453, 172],
			[444, 166],
			[431, 172],
			[412, 163],
			[403, 170],
			[386, 163],
			[378, 172],
			[364, 166],
			[351, 174],
			[336, 165],
			[327, 173],
			[315, 166]
		],
		'rock1'
	);
	p(
		g,
		[
			[310, 148],
			[326, 141],
			[343, 143],
			[361, 139],
			[379, 142],
			[396, 137],
			[414, 139],
			[433, 145],
			[449, 150],
			[459, 158],
			[445, 155],
			[433, 160],
			[418, 153],
			[402, 156],
			[392, 150],
			[376, 154],
			[363, 149],
			[348, 157],
			[337, 151],
			[323, 156]
		],
		'rock2'
	);
	// Uneven, contiguous sandstone ledges with a common upper-left light direction.
	for (const [q, k] of [
		[
			[
				[309, 156],
				[322, 154],
				[335, 158],
				[327, 164],
				[324, 174],
				[319, 179],
				[314, 171]
			],
			'rock2'
		],
		[
			[
				[332, 160],
				[343, 154],
				[353, 158],
				[351, 168],
				[345, 172],
				[347, 180],
				[339, 184],
				[332, 180],
				[335, 170]
			],
			'rock1'
		],
		[
			[
				[360, 154],
				[374, 151],
				[388, 155],
				[383, 161],
				[370, 163],
				[366, 174],
				[359, 181],
				[355, 177],
				[359, 166]
			],
			'rock2'
		],
		[
			[
				[390, 157],
				[405, 151],
				[419, 156],
				[414, 165],
				[407, 168],
				[409, 178],
				[400, 183],
				[392, 176],
				[396, 168]
			],
			'rock1'
		],
		[
			[
				[421, 159],
				[436, 154],
				[450, 161],
				[442, 166],
				[430, 166],
				[427, 176],
				[419, 182],
				[416, 176]
			],
			'rock2'
		],
		[
			[
				[453, 168],
				[466, 164],
				[480, 171],
				[480, 184],
				[467, 181],
				[461, 176],
				[449, 177]
			],
			'rock1'
		],
		[
			[
				[313, 158],
				[322, 156],
				[328, 158],
				[321, 160],
				[318, 166],
				[315, 164]
			],
			'rock3'
		],
		[
			[
				[364, 156],
				[374, 153],
				[382, 155],
				[375, 158],
				[369, 158],
				[366, 164]
			],
			'rock3'
		],
		[
			[
				[425, 160],
				[436, 156],
				[443, 161],
				[435, 162],
				[430, 166]
			],
			'rock3'
		]
	])
		p(g, q, k);

	p(
		g,
		[
			[300, 151],
			[310, 143],
			[326, 140],
			[343, 142],
			[361, 138],
			[379, 141],
			[396, 136],
			[414, 138],
			[433, 144],
			[451, 149],
			[465, 158],
			[480, 167],
			[480, 171],
			[461, 162],
			[449, 156],
			[432, 150],
			[417, 146],
			[402, 144],
			[390, 145],
			[378, 148],
			[362, 145],
			[349, 149],
			[334, 147],
			[320, 151],
			[309, 153]
		],
		'grass1'
	);
	p(
		g,
		[
			[300, 151],
			[310, 143],
			[326, 140],
			[343, 142],
			[361, 138],
			[379, 141],
			[396, 136],
			[414, 138],
			[433, 144],
			[451, 149],
			[465, 158],
			[480, 167],
			[480, 168],
			[465, 160],
			[451, 151],
			[433, 146],
			[414, 140],
			[396, 139],
			[379, 143],
			[361, 140],
			[343, 144],
			[326, 142],
			[310, 145]
		],
		'grass3'
	);
	// Citadel, architecture has a clear footprint and shared light direction.
	r(g, 322, 118, 91, 23, 'stone0');
	r(g, 324, 119, 85, 19, 'stone1');
	for (let x = 324; x < 410; x += 9) {
		r(g, x, 114, 5, 6, 'stone2');
		r(g, x, 114, 5, 1, 'stone3');
	}
	tower(g, 335, 102, 13, 37, 20, true);
	tower(g, 391, 94, 15, 43, 25, true);
	tower(g, 359, 73, 23, 67, 29, true);
	// Great hall and main gate sit on the same wall foundation.
	p(
		g,
		[
			[342, 119],
			[366, 99],
			[390, 119]
		],
		'roof0'
	);
	p(
		g,
		[
			[344, 118],
			[366, 101],
			[365, 118]
		],
		'roof2'
	);
	r(g, 345, 119, 42, 21, 'stone2');
	r(g, 379, 120, 8, 20, 'stone1');
	for (const x of [351, 378]) litWindow(g, x, 123, 3, 8);
	p(
		g,
		[
			[361, 140],
			[361, 129],
			[365, 125],
			[370, 125],
			[374, 129],
			[374, 140]
		],
		'dark'
	);
	r(g, 364, 131, 7, 9, 'stone0');
	r(g, 367, 130, 1, 10, 'dark');
	tower(g, 318, 117, 13, 25, 19, false);
	tower(g, 408, 113, 12, 28, 19, false);
	// Heraldic great hall: pointed rose window, dressed stone, copper finials.
	r(g, 364, 75, 12, 2, 'stone3');
	r(g, 364, 78, 2, 17, 'stone2');
	r(g, 375, 78, 2, 17, 'stone0');
	p(
		g,
		[
			[367, 92],
			[367, 83],
			[370, 79],
			[373, 83],
			[373, 92]
		],
		'dark'
	);
	p(
		g,
		[
			[368, 91],
			[368, 84],
			[370, 81],
			[372, 84],
			[372, 91]
		],
		'glass'
	);
	r(g, 370, 83, 1, 8, 'windowHi');
	r(g, 368, 87, 5, 1, 'stone0');
	r(g, 361, 94, 20, 2, 'stone3');
	r(g, 363, 96, 16, 2, 'stone0');
	p(
		g,
		[
			[359, 118],
			[366, 108],
			[373, 118]
		],
		'roof3'
	);
	r(g, 365, 108, 2, 9, 'gold');
	p(
		g,
		[
			[362, 126],
			[362, 121],
			[366, 117],
			[370, 121],
			[370, 126]
		],
		'stone0'
	);
	p(
		g,
		[
			[364, 125],
			[364, 121],
			[366, 119],
			[368, 121],
			[368, 125]
		],
		'glass'
	);
	r(g, 366, 120, 1, 5, 'windowHi');
	for (const x of [347, 385]) {
		r(g, x, 119, 2, 20, 'stone3');
		r(g, x + 2, 119, 1, 20, 'stone1');
		r(g, x - 1, 137, 4, 2, 'stone3');
	}
	p(
		g,
		[
			[359, 140],
			[359, 129],
			[363, 124],
			[366, 123],
			[371, 126],
			[376, 130],
			[376, 140],
			[374, 140],
			[374, 130],
			[370, 127],
			[366, 125],
			[363, 128],
			[361, 131],
			[361, 140]
		],
		'stone3'
	);
	r(g, 366, 133, 1, 5, 'gold');
	for (const x of [324, 415]) {
		r(g, x, 123, 2, 8, 'flag');
		r(g, x, 123, 2, 1, 'gold');
	}
	r(g, 315, 139, 108, 3, 'stone3');
	r(g, 315, 142, 108, 2, 'stone0');
	r(g, 327, 144, 85, 1, 'rock3');
	for (const [x, y, h] of [
		[305, 153, 20],
		[312, 150, 16],
		[427, 149, 27],
		[438, 151, 36],
		[449, 158, 21],
		[461, 164, 32],
		[474, 170, 36]
	])
		pine(g, x, y, h, x);
	// A fixed left headland is reflected with the same island waterline.
	p(
		g,
		[
			[0, 145],
			[22, 146],
			[36, 152],
			[53, 156],
			[65, 165],
			[53, 172],
			[38, 176],
			[25, 184],
			[0, 184]
		],
		'rock0'
	);
	p(
		g,
		[
			[0, 145],
			[22, 146],
			[36, 152],
			[53, 156],
			[65, 165],
			[54, 167],
			[42, 165],
			[31, 161],
			[16, 159],
			[0, 162]
		],
		'grass1'
	);
	p(
		g,
		[
			[0, 145],
			[22, 146],
			[36, 152],
			[53, 156],
			[65, 165],
			[53, 158],
			[36, 154],
			[22, 148],
			[0, 148]
		],
		'grass3'
	);
	for (const [x, y, h] of [
		[0, 153, 33],
		[12, 152, 25],
		[26, 155, 31],
		[40, 160, 18]
	])
		pine(g, x, y, h, x);
}
// Reusable artist-drawn foliage clusters: stepped silhouettes, nested masses, edge lights.
const crown = [
	[-27, -9],
	[-29, -15],
	[-25, -22],
	[-19, -22],
	[-18, -28],
	[-9, -31],
	[-3, -29],
	[4, -33],
	[12, -32],
	[17, -26],
	[24, -26],
	[29, -21],
	[29, -15],
	[34, -11],
	[32, -4],
	[27, 1],
	[20, 1],
	[17, 5],
	[9, 4],
	[3, 8],
	[-6, 7],
	[-12, 3],
	[-22, 4],
	[-26, 0],
	[-32, -2],
	[-32, -7]
];
function foliage(g, x, y, s, flip = 1) {
	const q = (pts, k) => shape(g, pts, k, x, y, s, flip);
	q(crown, 'leaf0');
	q(
		[
			[-27, -15],
			[-23, -22],
			[-16, -23],
			[-17, -27],
			[-9, -29],
			[-3, -27],
			[5, -31],
			[12, -30],
			[17, -24],
			[24, -24],
			[27, -20],
			[24, -16],
			[17, -15],
			[11, -19],
			[3, -14],
			[-4, -16],
			[-9, -11],
			[-18, -14],
			[-22, -8],
			[-28, -8]
		],
		'leaf1'
	);
	q(
		[
			[-24, -18],
			[-20, -22],
			[-13, -22],
			[-11, -27],
			[-5, -27],
			[-2, -24],
			[5, -28],
			[11, -28],
			[15, -24],
			[11, -21],
			[5, -23],
			[0, -19],
			[-6, -21],
			[-11, -17],
			[-18, -18],
			[-21, -15]
		],
		'leaf2'
	);
	q(
		[
			[-19, -22],
			[-13, -23],
			[-11, -26],
			[-5, -26],
			[-2, -24],
			[-8, -23],
			[-11, -20],
			[-17, -20]
		],
		'leaf3'
	);
	q(
		[
			[4, -29],
			[10, -29],
			[13, -26],
			[7, -26],
			[4, -24],
			[0, -25]
		],
		'leaf3'
	);
	q(
		[
			[16, -18],
			[22, -20],
			[27, -17],
			[27, -13],
			[21, -11],
			[15, -13],
			[10, -10],
			[6, -13],
			[10, -17]
		],
		'leaf1'
	);
	q(
		[
			[-24, -7],
			[-16, -10],
			[-11, -7],
			[-5, -9],
			[-1, -5],
			[-5, -1],
			[-12, -3],
			[-18, 0],
			[-23, -2]
		],
		'leaf1'
	);
	q(
		[
			[-13, -8],
			[-9, -8],
			[-7, -6],
			[-12, -5]
		],
		'leaf2'
	);
	q(
		[
			[8, -10],
			[14, -13],
			[20, -11],
			[19, -8],
			[13, -8],
			[10, -5],
			[5, -6]
		],
		'leaf2'
	);
}
function blossom(g, x, y, s, flip = 1) {
	const q = (pts, k) => shape(g, pts, k, x, y, s, flip);
	q(crown, 'bloom0');
	q(
		[
			[-29, -15],
			[-25, -22],
			[-19, -22],
			[-16, -28],
			[-8, -30],
			[-3, -27],
			[4, -32],
			[12, -31],
			[17, -25],
			[23, -25],
			[28, -20],
			[27, -14],
			[21, -12],
			[16, -16],
			[9, -12],
			[2, -15],
			[-5, -10],
			[-12, -14],
			[-20, -11],
			[-26, -8]
		],
		'bloom1'
	);
	q(
		[
			[-24, -19],
			[-19, -22],
			[-14, -22],
			[-12, -26],
			[-6, -27],
			[-2, -24],
			[-6, -20],
			[-11, -21],
			[-15, -17],
			[-20, -17]
		],
		'bloom2'
	);
	q(
		[
			[1, -28],
			[6, -30],
			[12, -29],
			[15, -25],
			[10, -23],
			[5, -25],
			[0, -22],
			[-2, -25]
		],
		'bloom2'
	);
	q(
		[
			[15, -19],
			[20, -22],
			[25, -20],
			[26, -16],
			[22, -14],
			[17, -15],
			[12, -13]
		],
		'bloom2'
	);
	q(
		[
			[-23, -8],
			[-16, -11],
			[-10, -8],
			[-5, -10],
			[-1, -6],
			[-4, -2],
			[-11, -4],
			[-17, -1],
			[-22, -4]
		],
		'bloom1'
	);
	q(
		[
			[3, -8],
			[10, -11],
			[16, -8],
			[20, -9],
			[24, -5],
			[19, -1],
			[12, -2],
			[7, 1],
			[1, -3]
		],
		'bloom1'
	);
	for (const [a, b] of [
		[-17, -22],
		[-9, -25],
		[7, -28],
		[20, -19],
		[-14, -7],
		[10, -7]
	]) {
		r(g, x + a * s * flip, y + b * s, Math.max(1, 2 * s), 1, 'bloom3');
		r(g, x + (a + 1) * s * flip, y + (b + 1) * s, 1, 1, 'bloom2');
	}
}
function oak(g, x, y, s, flip = 1, flowering = false, part = 'all') {
	const q = (pts, k) => shape(g, pts, k, x, y, s, flip);
	if (part !== 'crown') {
		q(
			[
				[-12, 0],
				[-7, -7],
				[-5, -25],
				[-7, -45],
				[-17, -65],
				[-13, -72],
				[-3, -59],
				[0, -40],
				[5, -58],
				[18, -77],
				[24, -76],
				[12, -59],
				[7, -42],
				[7, -18],
				[11, -5],
				[17, 0],
				[5, -1],
				[-1, -4],
				[-7, 0]
			],
			'bark0'
		);
		q(
			[
				[-6, -3],
				[-3, -19],
				[-3, -40],
				[-7, -56],
				[-3, -51],
				[2, -36],
				[1, -17],
				[5, -6],
				[2, -3]
			],
			'bark1'
		);
		q(
			[
				[1, -37],
				[6, -53],
				[16, -72],
				[19, -73],
				[10, -55],
				[6, -38]
			],
			'bark2'
		);
		q(
			[
				[-3, -22],
				[-1, -11],
				[-2, -6],
				[-4, -8]
			],
			'bark2'
		);
	}
	if (part !== 'trunk')
		for (const [a, b, z] of [
			[-22, -63, 0.8],
			[13, -69, 0.95],
			[-8, -90, 1.13],
			[25, -83, 0.86],
			[-30, -83, 0.87],
			[-3, -67, 1.1]
		])
			(flowering ? blossom : foliage)(g, x + a * s * flip, y + b * s, z * s, flip);
}
function tuft(g, x, y, s = 1, k = 'grass2') {
	shape(
		g,
		[
			[-5, 0],
			[-4, -4],
			[-2, -2],
			[-2, -7],
			[0, -4],
			[1, -9],
			[2, -3],
			[4, -6],
			[3, -1],
			[6, -3],
			[5, 0]
		],
		k,
		x,
		y,
		s
	);
}
function flowers(g, x, y, k = 'flower') {
	tuft(g, x, y, 0.65, 'grass2');
	r(g, x - 1, y - 5, 3, 1, k);
	r(g, x, y - 6, 1, 3, k);
	r(g, x, y - 5, 1, 1, 'gold');
}
function front(g, part) {
	if (part === 'base') {
		let left = [
			[0, 198],
			[18, 194],
			[40, 196],
			[59, 203],
			[77, 211],
			[91, 223],
			[112, 232],
			[130, 243],
			[145, 256],
			[158, 270],
			[0, 270]
		];
		let right = [
			[331, 270],
			[347, 255],
			[365, 244],
			[384, 230],
			[404, 220],
			[425, 207],
			[451, 197],
			[480, 196],
			[480, 270]
		];
		p(g, left, 'grass0');
		p(g, right, 'grass0');
		p(
			g,
			[
				[0, 198],
				[18, 194],
				[40, 196],
				[59, 203],
				[77, 211],
				[91, 223],
				[112, 232],
				[130, 243],
				[145, 256],
				[158, 270],
				[150, 270],
				[140, 260],
				[127, 249],
				[109, 237],
				[90, 229],
				[75, 216],
				[57, 208],
				[39, 201],
				[18, 199],
				[0, 203]
			],
			'grass2'
		);
		p(
			g,
			[
				[331, 270],
				[347, 255],
				[365, 244],
				[384, 230],
				[404, 220],
				[425, 207],
				[451, 197],
				[480, 196],
				[480, 201],
				[450, 202],
				[428, 212],
				[407, 225],
				[387, 235],
				[367, 249],
				[352, 260],
				[342, 270]
			],
			'grass2'
		);
		p(
			g,
			[
				[0, 222],
				[22, 216],
				[40, 222],
				[48, 229],
				[35, 235],
				[15, 230],
				[0, 235]
			],
			'grass1'
		);
		p(
			g,
			[
				[19, 256],
				[46, 244],
				[65, 246],
				[83, 258],
				[65, 265],
				[40, 263]
			],
			'grass1'
		);
		p(
			g,
			[
				[405, 241],
				[423, 229],
				[448, 228],
				[463, 239],
				[457, 251],
				[434, 254]
			],
			'grass1'
		);
		p(
			g,
			[
				[359, 268],
				[380, 254],
				[401, 255],
				[410, 264],
				[398, 270]
			],
			'grass1'
		);
		// Narrow winding trail, hand-placed paving and grass edges.
		p(
			g,
			[
				[12, 270],
				[32, 263],
				[60, 250],
				[70, 240],
				[65, 231],
				[52, 220],
				[53, 217],
				[62, 221],
				[80, 232],
				[88, 242],
				[81, 251],
				[61, 261],
				[43, 270]
			],
			'path0'
		);
		p(
			g,
			[
				[23, 270],
				[43, 262],
				[68, 249],
				[78, 242],
				[75, 236],
				[65, 225],
				[72, 230],
				[84, 241],
				[78, 249],
				[59, 259],
				[37, 270]
			],
			'path1'
		);
		for (const [x, y, w] of [
			[38, 264, 5],
			[54, 257, 6],
			[69, 248, 4],
			[77, 241, 3],
			[70, 233, 3],
			[55, 219, 2]
		])
			r(g, x, y, w, 1, 'path2');
		// Low mossy stones and pockets of grass, each composed as a connected cluster.
		const boulder = (x, y, z) => {
			shape(
				g,
				[
					[-9, 0],
					[-11, -3],
					[-7, -8],
					[-2, -10],
					[4, -9],
					[9, -5],
					[12, -3],
					[10, 0]
				],
				'rock0',
				x,
				y,
				z
			);
			shape(
				g,
				[
					[-10, -3],
					[-7, -8],
					[-2, -10],
					[4, -9],
					[7, -6],
					[1, -4],
					[-4, -5],
					[-8, -2]
				],
				'rock2',
				x,
				y,
				z
			);
			shape(
				g,
				[
					[-7, -8],
					[-2, -10],
					[4, -9],
					[1, -7],
					[-3, -7],
					[-6, -5]
				],
				'rock3',
				x,
				y,
				z
			);
			shape(
				g,
				[
					[-8, -1],
					[-5, -3],
					[0, -3],
					[2, -1],
					[7, -2],
					[10, 0]
				],
				'grass2',
				x,
				y,
				z
			);
		};
		for (const [x, y, z] of [
			[32, 232, 0.7],
			[107, 255, 0.55],
			[19, 268, 0.45],
			[365, 265, 0.62],
			[449, 258, 0.75],
			[462, 215, 0.45]
		])
			boulder(x, y, z);
		for (const [x, y] of [
			[47, 206],
			[75, 220],
			[109, 238],
			[130, 249],
			[349, 258],
			[379, 237],
			[420, 211],
			[449, 202]
		]) {
			tuft(g, x, y, 0.6, 'grass3');
			tuft(g, x + 4, y + 3, 0.8, 'grass1');
		}
		// Old stone arch overlooking the lake.
		const a = 405,
			b = 244;
		p(
			g,
			[
				[a, b],
				[a, b - 30],
				[a + 4, b - 39],
				[a + 11, b - 44],
				[a + 21, b - 45],
				[a + 30, b - 40],
				[a + 35, b - 30],
				[a + 35, b],
				[a + 26, b],
				[a + 26, b - 29],
				[a + 22, b - 35],
				[a + 15, b - 36],
				[a + 9, b - 30],
				[a + 9, b]
			],
			'rock1'
		);
		p(
			g,
			[
				[a, b],
				[a, b - 30],
				[a + 4, b - 39],
				[a + 11, b - 44],
				[a + 21, b - 45],
				[a + 30, b - 40],
				[a + 32, b - 36],
				[a + 26, b - 39],
				[a + 19, b - 41],
				[a + 11, b - 40],
				[a + 5, b - 33],
				[a + 4, b]
			],
			'rock3'
		);
		r(g, a + 26, b - 29, 3, 29, 'rock0');
		for (let i = 0; i < 5; i++) {
			r(g, a, b - 5 - i * 5, 9, 1, 'rock0');
			r(g, a + 26, b - 5 - i * 5, 9, 1, 'rock0');
		}
		r(g, a + 12, b - 43, 7, 2, 'grass2');
		r(g, a + 23, b - 41, 6, 2, 'grass3');
		// The foreground frames the scene, without animated camera or vegetation.
		oak(g, 15, 255, 0.93, 1, true, 'trunk');
		oak(g, 477, 252, 1.02, -1, false, 'trunk');
		return;
	}
	if (part === 'crowns') {
		oak(g, 15, 255, 0.93, 1, true, 'crown');
		oak(g, 477, 252, 1.02, -1, false, 'crown');
		return;
	}
	// Ground details retain their original draw order above the canopy.
	const grass = [
		[8, 263],
		[22, 258],
		[38, 238],
		[44, 244],
		[48, 209],
		[61, 212],
		[69, 218],
		[80, 224],
		[93, 234],
		[105, 239],
		[118, 250],
		[133, 260],
		[146, 268],
		[14, 239],
		[30, 248],
		[93, 263],
		[107, 268],
		[339, 267],
		[350, 258],
		[365, 251],
		[381, 239],
		[391, 231],
		[402, 221],
		[421, 213],
		[440, 205],
		[451, 211],
		[462, 230],
		[448, 260],
		[432, 254],
		[406, 263],
		[385, 265],
		[471, 265]
	];
	for (let i = 0; i < grass.length; i++) {
		let [x, y] = grass[i];
		tuft(g, x, y, [0.65, 1, 0.85][i % 3], i % 4 ? 'grass2' : 'grass3');
		if (i % 5 === 0) flowers(g, x + 4, y - 1, i % 2 ? 'gold' : 'flower');
	}
	// Wildflower drifts and fern fronds: hand-placed groups, not per-pixel noise.
	function fern(x, y, z, flip) {
		shape(
			g,
			[
				[0, 0],
				[0, -9],
				[-2, -13],
				[0, -12],
				[2, -8],
				[1, 0]
			],
			'grass2',
			x,
			y,
			z,
			flip
		);
		for (const [a, b] of [
			[0, -5],
			[0, -8],
			[0, -11]
		]) {
			shape(
				g,
				[
					[a, b],
					[a - 5, b - 3],
					[a - 7, b - 3],
					[a - 4, b],
					[a, b + 1]
				],
				'leaf2',
				x,
				y,
				z,
				flip
			);
			shape(
				g,
				[
					[a, b],
					[a + 4, b - 3],
					[a + 7, b - 3],
					[a + 5, b],
					[a, b + 1]
				],
				'leaf3',
				x,
				y,
				z,
				flip
			);
		}
	}
	for (const [x, y, z, f] of [
		[27, 241, 0.75, 1],
		[55, 211, 0.6, -1],
		[101, 246, 0.9, 1],
		[139, 268, 0.8, -1],
		[374, 259, 0.8, 1],
		[447, 223, 0.8, -1],
		[466, 269, 1, 1]
	])
		fern(x, y, z, f);
	for (const [x, y] of [
		[36, 247],
		[38, 251],
		[42, 249],
		[90, 233],
		[94, 236],
		[97, 238],
		[118, 259],
		[122, 262],
		[126, 264],
		[388, 247],
		[391, 250],
		[395, 246],
		[429, 226],
		[432, 229],
		[438, 230]
	])
		flowers(g, x, y, 'bloom2');
	// Ancient arch keystone, engraved gem and trailing ivy.
	p(
		g,
		[
			[419, 201],
			[423, 198],
			[427, 201],
			[426, 207],
			[420, 207]
		],
		'stone0'
	);
	r(g, 422, 202, 3, 3, 'magic');
	r(g, 423, 201, 1, 5, 'magic');
	for (const [x, y] of [
		[407, 211],
		[409, 215],
		[408, 219],
		[410, 223],
		[437, 212],
		[438, 218],
		[436, 222]
	]) {
		r(g, x, y, 1, 5, 'leaf1');
		r(g, x - 2, y, 3, 2, 'leaf2');
		r(g, x + 1, y + 2, 3, 2, 'leaf3');
	}
	// A weathered, fixed milestone beside the path.
	p(
		g,
		[
			[56, 241],
			[56, 233],
			[59, 230],
			[62, 232],
			[62, 241]
		],
		'rock0'
	);
	p(
		g,
		[
			[57, 240],
			[57, 233],
			[59, 231],
			[60, 233],
			[60, 240]
		],
		'rock2'
	);
	r(g, 58, 234, 2, 1, 'magic');
	r(g, 59, 233, 1, 3, 'magic');
	for (const [x, y] of [
		[83, 244],
		[399, 239]
	]) {
		r(g, x, y - 14, 2, 14, 'bark0');
		r(g, x - 3, y - 16, 8, 2, 'dark');
		r(g, x - 2, y - 14, 6, 6, 'dark');
		r(g, x - 1, y - 13, 4, 4, 'window');
		r(g, x, y - 12, 2, 2, 'windowHi');
		r(g, x - 3, y - 8, 8, 2, 'dark');
	}
}
function boat(g) {
	const x = 214,
		y = 210;
	p(
		g,
		[
			[x - 12, y - 2],
			[x + 14, y - 2],
			[x + 10, y + 2],
			[x - 8, y + 2]
		],
		'dark'
	);
	p(
		g,
		[
			[x - 10, y - 1],
			[x + 11, y - 1],
			[x + 8, y + 1],
			[x - 7, y + 1]
		],
		'boat'
	);
	r(g, x - 9, y - 2, 19, 1, 'path2');
	r(g, x, y - 16, 1, 14, 'bark1');
	p(
		g,
		[
			[x + 1, y - 16],
			[x + 10, y - 4],
			[x + 1, y - 4]
		],
		'sail'
	);
	p(
		g,
		[
			[x - 1, y - 12],
			[x - 7, y - 4],
			[x - 1, y - 4]
		],
		'stone2'
	);
}
const cloudShapes = [
	[
		[0, 11],
		[4, 10],
		[11, 10],
		[15, 7],
		[23, 7],
		[27, 4],
		[36, 4],
		[40, 1],
		[49, 1],
		[54, 4],
		[61, 4],
		[64, 7],
		[72, 7],
		[77, 10],
		[88, 10],
		[94, 12],
		[88, 14],
		[74, 14],
		[68, 16],
		[45, 15],
		[33, 16],
		[19, 14],
		[6, 14]
	],
	[
		[0, 9],
		[8, 8],
		[13, 6],
		[23, 6],
		[27, 3],
		[36, 2],
		[43, 4],
		[48, 4],
		[54, 7],
		[64, 7],
		[71, 9],
		[68, 11],
		[55, 12],
		[40, 11],
		[29, 12],
		[18, 11],
		[6, 11]
	],
	[
		[0, 12],
		[8, 11],
		[17, 11],
		[20, 8],
		[28, 8],
		[33, 5],
		[42, 5],
		[48, 2],
		[56, 3],
		[59, 6],
		[70, 6],
		[74, 9],
		[83, 10],
		[94, 10],
		[98, 12],
		[90, 14],
		[73, 14],
		[65, 15],
		[50, 14],
		[38, 16],
		[22, 15],
		[12, 13]
	]
];
// One artistic timeline. Midnight -> dawn -> noon -> dusk -> midnight, 80 seconds.
const CYCLE = 80;
// Periodic monotone cubic interpolation: matching derivatives at every keyframe,
// including midnight; no overshoot or phase-dependent palette branch.
function curve(values, phase) {
	const pos = mod(phase, 1) * 8,
		i = Math.floor(pos),
		u = pos - i;
	const a = values[(i + 7) % 8],
		b = values[i],
		c = values[(i + 1) % 8],
		d = values[(i + 2) % 8];
	const tangent = (x, y) => (x * y > 0 ? (2 * x * y) / (x + y) : 0);
	const m = tangent(b - a, c - b),
		n = tangent(c - b, d - c),
		u2 = u * u,
		u3 = u2 * u;
	return (2 * u3 - 3 * u2 + 1) * b + (u3 - 2 * u2 + u) * m + (-2 * u3 + 3 * u2) * c + (u3 - u2) * n;
}
const tracks = (frames) => frames[0].map((_, i) => frames.map((f) => f[i]));
const colorTrack = (frames) => tracks(frames.map(rgb));
const sample = (track, phase) =>
	track.map((channel) => clamp(Math.round(curve(channel, phase)), 0, 255));
const css = (c) => `rgb(${c.join(',')})`;
const mixRGB = (a, b, t) => a.map((v, i) => lerp(v, b[i], t));
const rgbHex = (c) =>
	'#' +
	c
		.map((v) =>
			Math.round(clamp(v, 0, 255))
				.toString(16)
				.padStart(2, '0')
		)
		.join('');
const skyFrames = [
	['#11162e', '#25294b', '#554b79', '#95769c', '#d6a6a9'], // midnight
	['#171b38', '#34365b', '#6b5d87', '#b28aab', '#e2ada9'], // first light
	['#39376e', '#826ba5', '#d391b1', '#f8b391', '#ffe2a4'], // dawn
	['#3876a7', '#68a5c8', '#a6cdd5', '#e7dfcb', '#fff0c4'], // morning
	['#3d83b1', '#62adc9', '#92cbd5', '#c8e4d8', '#fff1c4'], // noon
	['#4480ae', '#78a4c7', '#b4c4d5', '#eed8c4', '#ffe4ac'], // afternoon
	['#2a305d', '#73598d', '#cb729a', '#f4a07e', '#ffd19a'], // sunset
	['#171b38', '#343353', '#725376', '#b17c96', '#dca2a1'] // blue hour
];
const glowTrack = colorTrack([
	'#ffd1a5',
	'#ffc6b4',
	'#ffe4ab',
	'#fff3b7',
	'#fff3c3',
	'#ffdf9d',
	'#ffb38a',
	'#d997bd'
]);
const skyTracks = skyFrames[0].map((_, i) => colorTrack(skyFrames.map((f) => f[i])));
// The same lighting model is used for the landscape, clouds and water.
// Sunset gets its own warm/purple tint, rather than switching between palettes.
const lightingWeights = [0, 0.12, 1, 1.83, 2, 1.82, 1, 0.19];
const sunsetWeights = [0, 0, 0, 0, 0, 0.1, 0.63, 0.2];
function artisticTrack(n, d, u, shift = [0, 0, 0]) {
	const base = [n, d, u].map(rgb);
	return tracks(
		lightingWeights.map((level, i) => {
			const col =
				level <= 1 ? mixRGB(base[0], base[1], level) : mixRGB(base[1], base[2], level - 1);
			return col.map((v, j) => clamp(v + shift[j] * sunsetWeights[i], 0, 255));
		})
	);
}
const worldTracks = keys.map((k) =>
	artisticTrack(...palette[k], k === 'window' || k === 'windowHi' ? [0, 0, 0] : [8, -12, 5])
);
const cloudTracks = [
	artisticTrack('#565071', '#c68ba4', '#cbdfe0', [14, -18, 5]),
	artisticTrack('#8c779b', '#f5b7b4', '#fff5e2', [10, -14, -4]),
	artisticTrack('#373951', '#a47794', '#9bbfce', [9, -12, 8])
];
const waterTracks = [
	['#484c68', '#b7849c', '#8bc6c8'],
	['#2d4b60', '#907e91', '#62a8ae'],
	['#193d50', '#4c6f80', '#388a99'],
	['#142d42', '#385765', '#286b82']
].map((a) => artisticTrack(...a, [8, -10, 6]));
const waveTrack = artisticTrack('#a0a5ac', '#e4b0a1', '#d4e6dc', [12, -8, 2]);
const stars = [
	...Array.from({ length: 66 }, (_, i) => [
		mod(i * 73 + i * i * 19 + 11, W),
		mod(i * 29 + i * i * 7 + 7, 94),
		i % 7 ? '#c4c4cf' : '#fff0c6'
	])
];
function bands(g, cols, yy, height) {
	for (let y = 0; y < height; y++) {
		const f = (y / (height - 1)) * (cols.length - 1),
			i = Math.min(cols.length - 2, Math.floor(f));
		r(g, 0, yy + y, W, 1, css(mixRGB(cols[i], cols[i + 1], f - i).map(Math.round)));
	}
}
function build() {
	return {
		far: indexed(farLandscape),
		island: indexed(island),
		front: indexed((g) => front(g, 'base')),
		crowns: indexed((g) => front(g, 'crowns')),
		details: indexed((g) => front(g, 'details')),
		boat: indexed(boat),
		upper: canvas(),
		islandLive: canvas(),
		frame: canvas(),
		lastPalette: '',
		table: null
	};
}
// Continuous wind phase; anchored cloth, not an animation that resets with the day.
function wind(t) {
	return (
		Math.sin(t * 0.72) * 0.62 + Math.sin(t * 1.37 + 0.8) * 0.26 + Math.sin(t * 0.24 + 1.7) * 0.12
	);
}
function flags(world, t) {
	const g = world.islandLive.g;
	g.clearRect(0, 0, W, H);
	g.drawImage(world.island.c, 0, 0);
	const flag = css(world.table[keys.indexOf('flag')]),
		gold = css(world.table[keys.indexOf('gold')]);
	for (const [x, y, phase] of [
		[341, 73, 0.1],
		[398, 60, 1.5],
		[370, 35, 2.7]
	]) {
		for (let i = 1; i < 11; i++) {
			const u = (i - 1) / 9,
				shift = Math.round(u * (0.95 * Math.sin(t * 1.8 - u * 4 + phase) + 0.7 * wind(t)));
			const notch = i >= 8 ? Math.max(0, 3 - (11 - i)) : 0;
			r(g, x + i, y + shift, 1, notch ? 2 : 4, flag);
			if (notch) r(g, x + i, y + shift + 3, 1, 1, flag);
			if (i >= 2 && i <= 5) r(g, x + i, y + shift + 1, 1, 1, gold);
		}
	}
	return world.islandLive.c;
}
// Two local canopy warps preserve the trunks, foreground and individual pixel clusters.
function movingCrowns(g, source, t) {
	for (const [x, width, phase] of [
		[0, 120, 0.2],
		[360, 120, 2.1]
	]) {
		const shiftAt = (y) =>
			Math.round(
				(1.02 * Math.sin(t * 0.86 + phase + (y - 135) * 0.034) + 0.55 * wind(t)) *
					clamp((219 - y) / 70)
			);
		for (let y = 120; y < 242;) {
			const shift = shiftAt(y);
			let end = y + 1;
			while (end < 242 && shiftAt(end) === shift) end++;
			g.drawImage(source, x, y, width, end - y, x + shift, y, width, end - y);
			y = end;
		}
	}
}
function orbit(phase, moon = false) {
	const a = phase * Math.PI * 2 + (moon ? 0 : -Math.PI);
	return { x: 263 + 195 * Math.sin(a), y: 130 - 106 * Math.cos(a), altitude: Math.cos(a) };
}
// A pure elapsed-time sample. No timers, phase switches or one-second steps.
function lighting(world, phase) {
	const table = worldTracks.map((track) => sample(track, phase)),
		signature = table.map(rgbHex).join('');
	if (signature === world.lastPalette) return;
	world.lastPalette = signature;
	world.table = table;
	for (const l of [world.far, world.island, world.front, world.crowns, world.details, world.boat])
		recolor(l, table);
}
function sky(g, t, phase) {
	bands(
		g,
		skyTracks.map((track) => sample(track, phase)),
		0,
		SHORE + 1
	);
	const sun = orbit(phase),
		moon = orbit(phase, true);
	// A directional twilight glow remains visible while the sun is hidden by mountains.
	const twilight = curve([0, 0.09, 0.4, 0.1, 0, 0.09, 0.43, 0.13], phase);
	if (twilight > 0.001) {
		const x = sun.x,
			y = 128;
		const grad = g.createRadialGradient(x, y, 6, x, y, 185);
		const c = sample(glowTrack, phase);
		grad.addColorStop(0, `rgba(${c.join(',')},${twilight})`);
		grad.addColorStop(0.45, `rgba(${c.join(',')},${twilight * 0.4})`);
		grad.addColorStop(1, `rgba(${c.join(',')},0)`);
		g.fillStyle = grad;
		g.fillRect(0, 0, W, SHORE);
	}
	// Fixed stars fade continuously through astronomical and civil twilight.
	const starLight = curve([0.8, 0.59, 0.045, 0, 0, 0, 0.035, 0.62], phase);
	for (const [x, y, c] of stars) {
		g.globalAlpha = starLight * (0.85 + 0.15 * Math.sin(t * (0.6 + (x % 5) * 0.1) + y * 0.29));
		r(g, x, y, 1, 1, c);
	}
	for (const [x, y] of [
		[48, 24],
		[124, 39],
		[191, 16],
		[274, 31],
		[436, 19]
	]) {
		g.globalAlpha = starLight * (0.83 + 0.17 * Math.sin(t * 0.83 + x * 0.31));
		r(g, x - 1, y, 3, 1, '#f9e7cd');
		r(g, x, y - 1, 1, 3, '#f9e7cd');
		r(g, x, y, 1, 1, '#fff7e2');
	}
	g.globalAlpha = 1;
	// Same continuous orbit, opposite sides. Terrain occludes each disk naturally.
	for (const [isMoon, body] of [
		[true, moon],
		[false, sun]
	]) {
		const { altitude } = body,
			x = Math.round(body.x),
			y = Math.round(body.y);
		// Bodies descend behind opaque terrain; never fade the disk in mid-sky.
		if (y - 54 >= SHORE) continue;
		const visible = 1;
		const warmth = 1 - smooth((altitude - 0.06) / 0.6);
		const core = isMoon ? '#f9e7cb' : rgbHex(mixRGB(rgb('#fff0b0'), rgb('#ffba80'), warmth));
		const halo = g.createRadialGradient(x, y, 14, x, y, 54);
		const col = rgb(core),
			alpha = visible * (isMoon ? 0.16 : 0.26);
		halo.addColorStop(0, `rgba(${col.join(',')},${alpha})`);
		halo.addColorStop(0.45, `rgba(${col.join(',')},${alpha * 0.35})`);
		halo.addColorStop(1, `rgba(${col.join(',')},0)`);
		g.fillStyle = halo;
		g.fillRect(0, 0, W, SHORE);
		g.globalAlpha = visible;
		disk(g, x, y, 18, isMoon ? '#e7c9a0' : rgbHex(mixRGB(rgb('#ffdc91'), rgb('#e99269'), warmth)));
		disk(g, x - 1, y - 1, 16, core);
		if (isMoon) {
			shape(
				g,
				[
					[-10, -8],
					[-5, -10],
					[-2, -7],
					[-4, -4],
					[-9, -4]
				],
				'#d5b4b2',
				x,
				y
			);
			shape(
				g,
				[
					[6, 1],
					[10, 0],
					[12, 4],
					[8, 7],
					[5, 5]
				],
				'#e1c3bc',
				x,
				y
			);
			shape(
				g,
				[
					[-5, 8],
					[-1, 6],
					[3, 9],
					[1, 12],
					[-3, 12]
				],
				'#dfbfb7',
				x,
				y
			);
		} else {
			r(g, x - 9, y - 11, 10, 2, '#fff7c9');
			r(g, x - 13, y - 7, 3, 6, '#fff5c0');
		}
		g.globalAlpha = 1;
	}
	const [cloudBase, cloudTop, cloudShade] = cloudTracks.map((tr) => css(sample(tr, phase)));
	// Clouds retain their identity and wrap only after the entire silhouette is offscreen.
	for (const [i, xx, y, s, v] of [
		[0, 26, 35, 0.75, 5.1],
		[1, 183, 23, 0.9, 6.2],
		[2, 330, 46, 0.9, 4.6],
		[1, 64, 69, 0.72, 5.5],
		[0, 223, 73, 1.05, 6.8],
		[2, 431, 84, 0.76, 5.8]
	]) {
		const margin = Math.ceil(100 * s) + 8,
			x = Math.floor(mod(xx + margin + t * v, W + margin + 8) - margin);
		shape(g, cloudShapes[i], cloudShade, x, y + 2, s);
		shape(g, cloudShapes[i], cloudBase, x, y, s);
		shape(
			g,
			[
				[12, 10],
				[23, 8],
				[28, 5],
				[36, 5],
				[41, 2],
				[48, 2],
				[52, 5],
				[44, 5],
				[39, 8],
				[30, 7],
				[25, 10]
			],
			cloudTop,
			x,
			y,
			s
		);
		r(g, x + 17 * s, y + 11 * s, 24 * s, 1, cloudTop);
	}
}
function reflect(g, source, anchor, t, strength, compress = 1) {
	g.globalAlpha = strength;
	for (let y = anchor; y < H; y++) {
		const d = y - anchor,
			sy = anchor - 1 - Math.floor(d / compress);
		if (sy < 0) break;
		const shift = Math.round(
			Math.sin(d * 0.2 - t * 0.78) * Math.min(2.1, 0.32 + d * 0.021) +
				Math.sin(d * 0.093 - t * 0.49) * 0.62
		);
		g.drawImage(source, 0, sy, W, 1, shift, y, W, 1);
	}
	g.globalAlpha = 1;
}
function render(world, t) {
	const phase = mod(t, CYCLE) / CYCLE;
	lighting(world, phase);
	const islandFrame = flags(world, t);
	const u = world.upper.g,
		g = world.frame.g;
	u.clearRect(0, 0, W, H);
	u.save();
	u.beginPath();
	u.rect(0, 0, W, SHORE);
	u.clip();
	sky(u, t, phase);
	u.restore();
	u.drawImage(world.far.c, 0, 0);
	g.clearRect(0, 0, W, H);
	g.drawImage(world.upper.c, 0, 0);
	const water = waterTracks.map((track) => sample(track, phase));
	bands(g, water, SHORE, H - SHORE);
	reflect(g, world.upper.c, SHORE, t, 0.59, 1.02);
	reflect(g, islandFrame, ISLAND, t, 0.86, 0.54);
	reflect(g, world.boat.c, 212, t, 0.65, 1);
	g.globalAlpha = 0.18;
	bands(g, water, SHORE, H - SHORE);
	g.globalAlpha = 1;
	const wave = css(sample(waveTrack, phase));
	// Fixed wave identities travel in an extended strip; wrapping never changes visible lengths.
	for (let y = SHORE + 3, i = 0; y < H; y += 3 + Math.floor((y - SHORE) / 33), i++) {
		const depth = (y - SHORE) / (H - SHORE),
			spacing = Math.round(35 + depth * 47),
			count = Math.ceil((W + 80) / spacing) + 1,
			period = count * spacing;
		for (let j = 0; j < count; j++) {
			g.globalAlpha =
				(0.08 + depth * 0.09) * (0.72 + 0.28 * Math.sin(t * 0.8 + j * 1.9 + i * 0.71));
			const x = mod(j * spacing + y * 19 + t * (1.1 + depth * 1.4), period) - 40,
				len = Math.round((5 + depth * 20) * [0.65, 1, 0.48, 1.3][(i + j) % 4]);
			r(g, x, y, len, 1, wave);
			if ((i + j) % 5 === 0) r(g, x + len + 5, y, 3, 1, wave);
		}
	}
	g.globalAlpha = 1;
	g.drawImage(islandFrame, 0, 0);
	g.drawImage(world.boat.c, 0, 0);
	g.drawImage(world.front.c, 0, 0);
	movingCrowns(g, world.crowns.c, t);
	g.drawImage(world.details.c, 0, 0);
	return world.frame.c;
}
// Fixed 80-second cycle. Keep the procedural world independent of React.
export function mountEldervale(canvasElement) {
	const status = (state, reason = '') => {
		canvasElement.dataset.sceneState = state;
		canvasElement.dataset.sceneReason = reason;
	};
	status('loading');
	let g;
	try {
		g = canvasElement.getContext('2d', { alpha: false });
	} catch (error) {
		status('fallback', 'canvas-context-error');
		console.error('[Eldervale] Canvas initialization failed', error);
		return () => {};
	}
	if (!g) {
		status('fallback', 'canvas-unavailable');
		console.error('[Eldervale] Canvas 2D unavailable');
		return () => {};
	}
	let world = null,
		elapsed = 0,
		raf = 0,
		prev = null,
		last = -Infinity,
		visible = true,
		active = true,
		drawable = false,
		failed = false,
		frames = 0,
		fps = 30,
		cost = 0;
	const reduced = window.matchMedia('(prefers-reduced-motion: reduce)');
	function draw() {
		if (!visible || document.hidden || !active || !drawable || failed) return false;
		const started = performance.now();
		try {
			if (!world) world = build();
			const c = render(world, elapsed);
			g.imageSmoothingEnabled = false;
			const s = Math.max(canvasElement.width / W, canvasElement.height / H),
				w = Math.round(W * s),
				h = Math.round(H * s);
			g.drawImage(
				c,
				Math.round((canvasElement.width - w) / 2),
				Math.round((canvasElement.height - h) / 2),
				w,
				h
			);
			canvasElement.dataset.sceneFrame = String(++frames);
			canvasElement.dataset.sceneTime = elapsed.toFixed(3);
			cost = cost * 0.9 + (performance.now() - started) * 0.1;
			// Change cadence, never replace the scene due to slow hardware.
			if (frames % 30 === 0) {
				fps = cost > 28 ? 24 : cost > 12 ? 30 : 60;
				canvasElement.dataset.sceneTargetFps = String(fps);
			}
			return true;
		} catch (error) {
			failed = true;
			status('fallback', 'render-error');
			console.error('[Eldervale] Rendering failed', error);
			return false;
		}
	}
	function resize() {
		const b = canvasElement.getBoundingClientRect();
		drawable = b.width > 0 && b.height > 0;
		if (drawable) {
			const d = Math.min(window.devicePixelRatio || 1, 2),
				w = Math.max(1, Math.round(b.width * d)),
				h = Math.max(1, Math.round(b.height * d));
			if (canvasElement.width !== w || canvasElement.height !== h) {
				canvasElement.width = w;
				canvasElement.height = h;
				draw();
			}
		}
		sync();
	}
	function pauseReason() {
		if (!active) return 'unmounted';
		if (document.hidden) return 'document-hidden';
		if (!visible) return 'offscreen';
		if (!drawable) return 'zero-size';
		if (reduced.matches) return 'reduced-motion';
		return '';
	}
	function tick(now) {
		raf = 0;
		if (failed || pauseReason()) {
			sync();
			return;
		}
		if (prev !== null) elapsed += Math.min(now - prev, 100) / 1000;
		prev = now;
		if (now - last >= 1000 / fps - 1.5) {
			if (!draw()) return;
			last = now;
		}
		if (!failed) raf = requestAnimationFrame(tick);
	}
	function sync() {
		if (failed || !active) return;
		const reason = pauseReason();
		if (reason) {
			if (raf) cancelAnimationFrame(raf);
			raf = 0;
			prev = null;
			if (reason === 'reduced-motion' && !frames) draw();
			if (!failed) status('paused', reason);
		} else if (!raf) {
			prev = null;
			last = -Infinity;
			if (draw()) {
				status('running');
				raf = requestAnimationFrame(tick);
			}
		}
	}
	// Start from actual dimensions; observer delivery is asynchronous in WebView2.
	const ro = typeof ResizeObserver === 'function' ? new ResizeObserver(resize) : null;
	ro?.observe(canvasElement);
	const io =
		typeof IntersectionObserver === 'function'
			? new IntersectionObserver(([entry]) => {
					if (!entry) return;
					visible = entry.isIntersecting;
					resize();
				})
			: null;
	io?.observe(canvasElement);
	window.addEventListener('resize', resize);
	document.addEventListener('visibilitychange', resize);
	reduced.addEventListener('change', sync);
	resize();
	return () => {
		active = false;
		cancelAnimationFrame(raf);
		ro?.disconnect();
		io?.disconnect();
		window.removeEventListener('resize', resize);
		document.removeEventListener('visibilitychange', resize);
		reduced.removeEventListener('change', sync);
		world = null;
	};
}
