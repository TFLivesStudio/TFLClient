/** Joint choreography with a constrained cloth surface. */
import type { SkinViewer } from 'skinview3d';
import {CapeCloth,deformCape,restoreCape} from './capeCloth';
export type CharacterEvent = 'idle' | 'prepare' | 'launch' | 'success' | 'error';
export interface CharacterPose {
	chest: number;
	depth: number;
	footYaw: number;
	footSpread: number;
	shift: number;
	headZ: number;
	headX: number;
	headY: number;
	bodyX: number;
	bodyY: number;
	bodyZ: number;
	leftArmX: number;
	leftArmZ: number;
	rightArmX: number;
	rightArmZ: number;
	leftLegX: number;
	rightLegX: number;
	lift: number;
}
const rest = (): CharacterPose => ({
	chest: 0,
	depth: 0,
	footYaw: 0,
	footSpread: 0,
	shift: 0,
	headZ: 0,
	headX: 0,
	headY: 0,
	bodyX: 0,
	bodyY: 0,
	bodyZ: 0,
	leftArmX: 0,
	leftArmZ: 0.055,
	rightArmX: 0,
	rightArmZ: -0.055,
	leftLegX: 0,
	rightLegX: 0,
	lift: 0
});
export const clamp = (v: number, min: number, max: number) => Math.max(min, Math.min(max, v));
const smooth = (v: number) => {
	const x = clamp(v, 0, 1);
	return x * x * (3 - 2 * x);
};
/** Irregular quiet pauses, anticipation, held glance and return; radians.
 * This is pose-only: no geometry, mesh scales, elbow/knee joints or auto yaw. */
export function idleGlance(time: number): { yaw: number; anticipation: number } {
	const local = Math.max(0, time) % 53;
	for (const [start, duration, direction] of [
		[7.4, 4.1, -1],
		[22.8, 4.7, 1],
		[43.2, 3.8, -1]
	]) {
		const elapsed = local - start;
		if (elapsed < 0 || elapsed >= duration) continue;
		const turn = smooth((elapsed - 0.3) / 0.8);
		const returning = 1 - smooth((elapsed - (duration - 1.2)) / 1.2);
		return {
			yaw: direction * 0.27 * turn * returning,
			anticipation: Math.sin(Math.PI * clamp(elapsed / 0.65, 0, 1)) * 0.022
		};
	}
	return { yaw: 0, anticipation: 0 };
}
/** Calm home-only choreography. No locomotion, procedural weight transfer,
 * continuous head scanning or oscillating body yaw. Breath and glance channels
 * are independent, with zero velocity at their endpoints. */
export const HOME_FACING = -Math.PI / 6;
export const HOME_FOOT_YAW = Math.PI / 8;
const ease = (v: number) => {
 const x=clamp(v,0,1);
 return x*x*x*(x*(x*6-15)+10);
};
// Irregular but authored breathing phrases: inhale, short suspension,
// longer exhale and quiet rest. Values in seconds, amplitude in model pixels.
const breaths = [
 [1.64,.16,2.35,.28,.32],
 [1.72,.12,2.41,.32,.34],
 [1.58,.15,2.26,.27,.30],
 [1.83,.18,2.52,.31,.37],
 [1.68,.12,2.30,.38,.31],
 [1.74,.17,2.44,.24,.35],
 [1.61,.14,2.28,.34,.30],
 [1.86,.16,2.52,.33,.36],
] as const;
const breathPeriod=breaths.reduce((n,b)=>n+b[0]+b[1]+b[2]+b[3],0);
export function homeBreath(time:number):number {
 let local=((time%breathPeriod)+breathPeriod)%breathPeriod;
 for(const [inhale,hold,exhale,pause,amplitude] of breaths){
  const length=inhale+hold+exhale+pause;
  if(local>=length){local-=length;continue;}
  if(local<inhale)return amplitude*ease(local/inhale);
  if(local<inhale+hold)return amplitude;
  if(local<inhale+hold+exhale)return amplitude*(1-ease((local-inhale-hold)/exhale));
  return 0;
 }
 return 0;
}
// Long quiet stretches; a look leads with the head, settles briefly and
// returns to the same relaxed direction. No torso oscillation.
const homeLooks = [
 [12.8,.98,1.9,1.35,-.24,.018],
 [33.6,1.15,2.2,1.48,.29,-.028],
 [57.4,.94,1.45,1.36,-.18,.05],
 [81.3,1.22,2.05,1.55,.23,.014],
 [103.2,1.06,1.72,1.4,-.27,-.022],
] as const;
function homeLook(time:number) {
 const t=((time%119)+119)%119;
 for(const [start,turn,hold,back,yaw,pitch] of homeLooks){
  const elapsed=t-start;
  if(elapsed<0||elapsed>=turn+hold+back)continue;
  const amount=elapsed<turn?ease(elapsed/turn):elapsed<turn+hold?1:1-ease((elapsed-turn-hold)/back);
  return {yaw:yaw*amount,pitch:pitch*amount};
 }
 return {yaw:0,pitch:0};
}
export function sampleHomeIdle(time:number,p:CharacterPose=rest()):CharacterPose{
 const breath=homeBreath(time),shoulder=homeBreath(time-.16),neck=homeBreath(time-.10);
 const look=homeLook(time);
 Object.assign(p,rest());
 // Fixed, relaxed asymmetry. No oscillating lateral channels.
 p.chest=breath;
 p.depth=breath*.10;
 p.bodyX=.009-breath*.036;
 p.headX=.025-neck*.045+look.pitch;
 p.headY=.14+look.yaw;
 p.headZ=-.014-look.yaw*.045;
 p.leftArmX=.033-shoulder*.078;
 p.rightArmX=-.052-shoulder*.082;
 p.leftArmZ=.079+shoulder*.073;
 p.rightArmZ=-.092-shoulder*.077;
 // Minecraft has single rigid legs. 45° total toe-out, with enough
 // separation for the two square leg meshes not to intersect.
 p.footYaw=HOME_FOOT_YAW;
 p.footSpread=.88;
 return p;
}

export interface Spring {
	value: number;
	velocity: number;
}
/** Semi-implicit spring, bounded delta/substeps for suspension and 15/24/60 Hz stability. */
export function stepSpring(s: Spring, target: number, delta: number, min: number, max: number) {
	const dt = clamp(Number.isFinite(delta) ? delta : 0, 0, 0.1);
	const steps = Math.max(1, Math.ceil(dt * 120)),
		h = dt / steps;
	for (let i = 0; i < steps; i++) {
		s.velocity += ((target - s.value) * 70 - s.velocity * 15) * h;
		s.value += s.velocity * h;
		if (s.value < min || s.value > max) {
			s.value = clamp(s.value, min, max);
			s.velocity = 0;
		}
	}
}
export class CharacterController {
	readonly pose = rest();
	readonly target = rest();
	yaw = 0;
	headTargetX = 0;
	headTargetY = 0;
	dragging = false;
	state: CharacterEvent = 'idle';
	cape: { pitch: Spring; roll: Spring } | null = null;
	capeSteps = 0;
	cloth: CapeCloth | null = null;
	private previousYaw = 0;
	private previousLift = 0;
	private verticalSpeed = 0;
	private clock = 0;
	private gesture = 0;
	private gestureElapsed = 0;
	private lastHover = -20;
	private tracking = false;
	constructor(readonly profile: 'home'|'studio' = 'studio') {
		if(profile==='home'){sampleHomeIdle(0,this.pose);sampleHomeIdle(0,this.target);}
	}
	get pointerTracking() { return this.tracking; }
	get greeting() {
		return this.gesture > 0;
	}
	greet() {
		if(this.profile==='home')return;
		this.gesture = 1.7;
		this.gestureElapsed = 0;
	}
	hover() {
		if(this.profile==='home')return;
		if (this.clock - this.lastHover > 12) {
			this.lastHover = this.clock;
			this.greet();
		}
	}
	look(x: number, y: number) {
		if(this.profile==='home')return;
		this.tracking = true;
		this.headTargetY = clamp(x, -0.35, 0.35);
		this.headTargetX = clamp(y, -0.18, 0.18);
	}
	releaseLook() {
		this.tracking = false;
		this.headTargetX = this.headTargetY = 0;
	}
	resetView() {
		this.yaw = 0;
		this.previousYaw = 0;
		this.cloth = null;
		this.releaseLook();
	}
	setEvent(event: CharacterEvent) {
		if(this.profile==='home'){this.state='idle';return;}
		if (event !== this.state && event === 'success') this.greet();
		this.state = event;
	}
	step(delta: number, animated: boolean, hasCape: boolean, full: boolean) {
		const dt = clamp(Number.isFinite(delta) ? delta : 0, 0, 0.1);
		if (!animated) {
			Object.assign(this.pose, rest());
			this.gesture = 0;
			this.gestureElapsed = 0;
			this.cape = null;
			this.cloth = null;
			this.previousYaw = this.yaw;
			this.previousLift = 0;
			this.verticalSpeed = 0;
			return this.pose;
		}
		this.clock += dt;
		if (this.gesture > 0) {
			this.gesture -= dt;
			this.gestureElapsed += dt;
		}
		const p = this.target,
			t = this.clock;
		Object.assign(p, rest());
		p.headX = this.dragging ? 0 : this.headTargetX;
		p.headY = this.dragging ? 0 : this.headTargetY;
		// A short inhale, longer release and a rest at the bottom. The shoulders
		// follow the rib cage with a small delay, independent of the gaze.
		if(this.profile==='home') {
			sampleHomeIdle(t,p);
		} else if ((this.state === 'idle' || this.state === 'success') && this.gesture <= 0) {
			const phase = (t * 0.234 + 0.035 * Math.sin(t * 0.64)) % 1;
			const breath = phase < 0.39 ? smooth(phase / 0.39) : 1 - smooth((phase - 0.39) / 0.55);
			const shoulders = 0.5 - 0.5 * Math.cos(phase * Math.PI * 2);
			const settle = Math.sin(0.62 * t + 0.24 * Math.sin(0.94 * t));
			const hands = Math.sin(t * 1.15 + 0.4);
			p.chest = breath * (0.48 + 0.055 * Math.sin(t * 0.44));
			p.shift = settle * 0.31;
			p.bodyX = 0.006 - 0.024 * breath;
			p.bodyZ = -0.018 * settle;
			p.bodyY = 0.035 * Math.sin(0.62 * t - 0.6);
			p.leftArmX = -0.048 + 0.053 * hands - 0.044 * shoulders;
			p.rightArmX = -0.048 - 0.053 * hands - 0.044 * shoulders;
			p.leftArmZ = 0.066 + 0.054 * shoulders + 0.016 * settle;
			p.rightArmZ = -0.066 - 0.054 * shoulders + 0.016 * settle;
			if (!this.tracking && !this.dragging) {
				const glance = idleGlance(t);
				p.headY = glance.yaw + 0.028 * Math.sin(0.87 * t);
				p.headX = 0.042 - 0.05 * breath + glance.anticipation + 0.016 * Math.sin(0.75 * t);
				p.headZ = 0.027 * Math.sin(0.62 * t - 0.8) - 0.08 * glance.yaw;
				p.bodyY += glance.yaw * 0.26;
			}
		}
		if (this.state === 'prepare' || this.state === 'launch') {
			const stride = Math.sin(t * 5) * (this.state === 'launch' ? 0.32 : 0.1);
			p.leftLegX = stride;
			p.rightLegX = -stride;
			p.leftArmX = -stride * 0.65;
			p.rightArmX = stride * 0.65;
			p.bodyX = 0.045;
		} else if (this.state === 'error') {
			p.headX = 0.12;
			p.bodyX = 0.025;
			p.headY = Math.sin(t * 7) * 0.07;
		}
		// Launch/prepare/error have priority over a greeting that was already
		// playing. Idle never overwrites explicit pointer tracking or gestures.
		if (this.gesture > 0 && (this.state === 'idle' || this.state === 'success')) {
			const envelope = Math.sin(Math.PI * clamp(this.gestureElapsed / 1.7, 0, 1));
			p.rightArmX = -2.3 * envelope;
			p.rightArmZ = -0.2 - Math.sin(this.gestureElapsed * 12) * 0.22 * envelope;
			p.bodyY = -0.035 * envelope;
			p.headY *= 0.4;
		}
		const blend = 1 - Math.exp(-dt * 12);
		for (const key of Object.keys(this.pose) as (keyof CharacterPose)[])
			this.pose[key] += (p[key] - this.pose[key]) * blend;
		if (!hasCape) {
			this.cape = null;
			this.cloth = null;
			this.previousYaw=this.yaw;
			this.previousLift=this.pose.lift+this.pose.chest;
			this.verticalSpeed=0;
			return this.pose;
		}
		this.cape ??= { pitch: { value: 0.19, velocity: 0 }, roll: { value: 0, velocity: 0 } };
		const yawSpeed = dt > 0 ? clamp((this.yaw - this.previousYaw) / dt, -12, 12) : 0;
		const liftSpeed = dt > 0 ? (this.pose.lift + this.pose.chest - this.previousLift) / dt : 0;
		const acceleration = dt > 0 ? clamp((liftSpeed - this.verticalSpeed) / dt, -8, 8) : 0;
		const amplitude = full ? 1 : 0.45;
		const strideForce = Math.abs(this.pose.leftLegX) * 0.28;
		const pitch =
			0.19 +
			(Math.abs(yawSpeed) * 0.018 +
				strideForce +
				Math.abs(acceleration) * 0.009 +
				Math.abs(this.pose.bodyX) * 0.5) *
				amplitude;
		const roll = clamp(-yawSpeed * 0.025 * amplitude - this.pose.bodyY * 0.4, -0.18, 0.18);
		stepSpring(this.cape.pitch, pitch, dt, 0.13, 0.65);
		stepSpring(this.cape.roll, roll, dt, -0.2, 0.2);
		this.cloth ??= new CapeCloth();
		this.cloth.step(dt,this.cape.pitch.value,this.cape.roll.value,yawSpeed);
		this.capeSteps++;
		this.previousYaw = this.yaw;
		this.previousLift = this.pose.lift + this.pose.chest;
		this.verticalSpeed = liftSpeed;
		return this.pose;
	}
}

// Capture the actual skinview3d pivots (including its slight leg overlap).
const legOrigins = new WeakMap<object,{left:number;right:number}>();

/** Anchor the lower edge of the tunic to the hips. Arms and head follow
 * the rotated shoulder line. Legs and the mesh's inner/outer UVs stay fixed. */
export function applyCharacterPose(
	current: Pick<SkinViewer, 'playerObject' | 'playerWrapper'>,
	controller: CharacterController
) {
	const p = controller.pose,
		player = current.playerObject,
		skin = player.skin;
	const topX = p.shift - 12 * p.bodyZ,
		topZ = 12 * p.bodyX;
	skin.body.scale.y = 1 + p.chest / 12;
	skin.body.scale.z = 1 + p.depth;
	skin.body.position.set(topX / 2, -6 + p.chest / 2, topZ / 2);
	skin.head.position.set(topX, p.chest, topZ);
	skin.head.rotation.set(p.headX, p.headY, p.headZ);
	const dx = 5 * Math.cos(p.bodyY),
		dz = 5 * Math.sin(p.bodyY);
	skin.leftArm.position.set(topX + dx, -2 + p.chest + 5 * p.bodyZ, topZ - dz);
	skin.rightArm.position.set(topX - dx, -2 + p.chest - 5 * p.bodyZ, topZ + dz);
	player.cape.position.set(topX, 8 + p.chest, -2 + topZ);
	// Preserve skinview3d's outward-facing cape UV orientation while following the torso.
	player.cape.rotation.y = Math.PI + p.bodyY;
	skin.body.rotation.set(p.bodyX, p.bodyY, p.bodyZ);
	skin.leftArm.rotation.set(p.leftArmX, p.bodyY, p.leftArmZ);
	skin.rightArm.rotation.set(p.rightArmX, p.bodyY, p.rightArmZ);
	skin.leftLeg.rotation.set(p.leftLegX,p.footYaw,0);
	skin.rightLeg.rotation.set(p.rightLegX,-p.footYaw,0);
	let origin=legOrigins.get(skin);
	if(!origin){origin={left:skin.leftLeg.position.x,right:skin.rightLeg.position.x};legOrigins.set(skin,origin);}
	skin.leftLeg.position.x = origin.left+p.footSpread;
	skin.rightLeg.position.x = origin.right-p.footSpread;
	player.position.y = p.lift;
	current.playerWrapper.rotation.y = controller.yaw;
	if (player.cape.visible) {
		player.cape.rotation.x = controller.cape?.pitch.value ?? 0.19;
		player.cape.rotation.z = (controller.cape?.roll.value ?? 0)*0.35;
		if(controller.cloth)deformCape(player.cape.cape,controller.cloth);
		else restoreCape(player.cape.cape);
	}else restoreCape(player.cape.cape);
}
