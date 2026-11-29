"use client";

import { useEffect, useMemo, useRef, useState } from "react";
import { Canvas, useFrame, useLoader, useThree } from "@react-three/fiber";
import { Color, Group, LinearFilter, MeshStandardMaterial, PerspectiveCamera, SRGBColorSpace, TextureLoader } from "three";
import { RoundedBoxGeometry } from "three/addons/geometries/RoundedBoxGeometry.js";

// Geometry is adapted from NovyDeck's own Remotion Deck3D scene, not a third-party model.
const shell = new RoundedBoxGeometry(5.94, 0.36, 3.9, 6, 0.3);
const base = new RoundedBoxGeometry(6.02, 0.1, 3.98, 6, 0.33);
const face = new RoundedBoxGeometry(5.78, 0.04, 3.72, 4, 0.22);
const cap = new RoundedBoxGeometry(1.035, 0.31, 1.02, 4, 0.12);
const keys = Array.from({ length: 15 }, (_, i) => `assets/key-${String(i).padStart(2, "0")}.webp`);

export type StoryStepIndex = 0 | 1 | 2 | 3;

interface StepPreset {
  rotation: [number, number, number];
  shellColor: string;
  baseColor: string;
  faceColor: string;
  highlightedKeys: number[];
  pressedKey: number | null;
  emissiveColor: string;
  emissiveIntensity: number;
  textureShift: number;
}

// Camera sits 12 deg above the front key-normal axis; step presets add only subtle <= 2 deg accents
const CAMERA_ELEVATION_DEG = 12;
const CAMERA_ELEVATION_RAD = (CAMERA_ELEVATION_DEG * Math.PI) / 180;

const STEP_PRESETS: Record<StoryStepIndex, StepPreset> = {
  // 0: Macro lancée — touche centrale-gauche illuminée en bleu et enfoncée
  0: {
    rotation: [0, -0.03, 0],
    shellColor: "#16191F",
    baseColor: "#101318",
    faceColor: "#1E232C",
    highlightedKeys: [6],
    pressedKey: 6,
    emissiveColor: "#3478F6",
    emissiveIntensity: 0.42,
    textureShift: 0,
  },
  // 1: Touche ON/OFF — bascule d'état/icône avec accent vert vérifié
  1: {
    rotation: [0.015, 0.03, 0],
    shellColor: "#16191F",
    baseColor: "#101318",
    faceColor: "#1E232C",
    highlightedKeys: [7],
    pressedKey: 7,
    emissiveColor: "#22C58B",
    emissiveIntensity: 0.46,
    textureShift: 0,
  },
  // 2: Changement de profil / page — décalage des icônes et rangée active
  2: {
    rotation: [-0.015, -0.035, 0],
    shellColor: "#141B29",
    baseColor: "#0E1420",
    faceColor: "#1D273B",
    highlightedKeys: [0, 1, 2, 3, 4],
    pressedKey: 2,
    emissiveColor: "#3478F6",
    emissiveIntensity: 0.28,
    textureShift: 5,
  },
  // 3: Thème / couleur du châssis — finition argent clair (0.17.0)
  3: {
    rotation: [0.01, 0.03, 0],
    shellColor: "#C4CEDC",
    baseColor: "#99A6B8",
    faceColor: "#D8E0EC",
    highlightedKeys: [12],
    pressedKey: null,
    emissiveColor: "#3478F6",
    emissiveIntensity: 0.24,
    textureShift: 5,
  },
};

function Hardware({ activeStep }: { activeStep: StoryStepIndex }) {
  const group = useRef<Group>(null);
  const shellMatRef = useRef<MeshStandardMaterial>(null);
  const baseMatRef = useRef<MeshStandardMaterial>(null);
  const faceMatRef = useRef<MeshStandardMaterial>(null);
  const keyGroupRefs = useRef<(Group | null)[]>([]);
  const keyMatRefs = useRef<(MeshStandardMaterial | null)[]>([]);

  const [pointerLit, setPointerLit] = useState<number | null>(null);
  const [toggleOn, setToggleOn] = useState(true);
  const target = useRef({ x: 0, y: 0 });
  const reduced = useRef(false);

  const textures = useLoader(TextureLoader, keys);
  useMemo(() => {
    textures.forEach((texture) => {
      texture.colorSpace = SRGBColorSpace;
      texture.minFilter = LinearFilter;
      texture.magFilter = LinearFilter;
    });
  }, [textures]);

  const targetShellColor = useMemo(() => new Color(), []);
  const targetBaseColor = useMemo(() => new Color(), []);
  const targetFaceColor = useMemo(() => new Color(), []);
  const targetCapColor = useMemo(() => new Color(), []);
  const targetEmissiveColor = useMemo(() => new Color(), []);

  useEffect(() => {
    const preference = window.matchMedia("(prefers-reduced-motion: reduce)");
    const updatePreference = () => {
      reduced.current = preference.matches;
    };
    const onPointer = (event: Event) => {
      const { x, y } = (event as CustomEvent<{ x: number; y: number }>).detail;
      target.current.x = x;
      target.current.y = y;
      setPointerLit(Math.max(0, Math.min(14, Math.floor((x + 0.5) * 5) + Math.floor((y + 0.5) * 3) * 5)));
    };
    const onPointerLeave = () => {
      target.current.x = 0;
      target.current.y = 0;
      setPointerLit(null);
    };
    updatePreference();
    preference.addEventListener("change", updatePreference);
    window.addEventListener("novydeck:hero-pointer", onPointer);
    window.addEventListener("novydeck:hero-pointer-leave", onPointerLeave);
    return () => {
      preference.removeEventListener("change", updatePreference);
      window.removeEventListener("novydeck:hero-pointer", onPointer);
      window.removeEventListener("novydeck:hero-pointer-leave", onPointerLeave);
    };
  }, []);

  // Subtle ON/OFF toggle cycle when step 1 is active (paused under reduced motion)
  useEffect(() => {
    if (activeStep !== 1) {
      setToggleOn(true);
      return;
    }
    if (reduced.current) return;
    const timer = window.setInterval(() => {
      setToggleOn((prev) => !prev);
    }, 1500);
    return () => window.clearInterval(timer);
  }, [activeStep]);

  const preset = STEP_PRESETS[activeStep] ?? STEP_PRESETS[0];

  useFrame(({ clock }, delta) => {
    if (!group.current) return;
    const t = target.current;
    const quiet = reduced.current;
    const dt = Math.min(delta, 0.05);
    const ease = 1 - Math.exp(-dt * (quiet ? 14 : 6.2));
    const idleRot = quiet ? 0 : Math.sin(clock.elapsedTime * 0.55) * 0.015;
    const idleY = quiet ? 0 : Math.sin(clock.elapsedTime * 0.75) * 0.02;

    group.current.rotation.x += (preset.rotation[0] + t.y * 0.04 - group.current.rotation.x) * ease;
    group.current.rotation.y += (preset.rotation[1] + t.x * 0.06 + idleRot - group.current.rotation.y) * ease;
    group.current.rotation.z += (preset.rotation[2] + t.x * 0.01 - group.current.rotation.z) * ease;
    group.current.position.y += (idleY - group.current.position.y) * ease;

    // Smooth chassis colour interpolation (400-600ms feel)
    targetShellColor.set(preset.shellColor);
    targetBaseColor.set(preset.baseColor);
    targetFaceColor.set(preset.faceColor);
    shellMatRef.current?.color.lerp(targetShellColor, ease);
    baseMatRef.current?.color.lerp(targetBaseColor, ease);
    faceMatRef.current?.color.lerp(targetFaceColor, ease);

    const isLightChassis = activeStep === 3;

    for (let i = 0; i < 15; i++) {
      const kGroup = keyGroupRefs.current[i];
      const kMat = keyMatRefs.current[i];
      const isPointer = pointerLit === i;
      const isHighlighted = preset.highlightedKeys.includes(i);
      const isStep1Toggle = activeStep === 1 && i === 7;
      const isPressed =
        preset.pressedKey === i && (activeStep !== 1 || toggleOn);

      if (kGroup) {
        const targetY = isPressed ? 0.215 : 0.27;
        kGroup.position.y += (targetY - kGroup.position.y) * ease;
      }

      if (kMat) {
        const lit = isPointer || isHighlighted;
        const baseCapHex = isLightChassis ? "#273041" : "#151922";
        const litCapHex = isLightChassis ? "#334157" : "#252D3D";
        targetCapColor.set(lit ? litCapHex : baseCapHex);
        kMat.color.lerp(targetCapColor, ease);

        if (isStep1Toggle) {
          targetEmissiveColor.set(toggleOn ? "#22C58B" : "#3478F6");
        } else if (isPointer) {
          targetEmissiveColor.set("#3478F6");
        } else if (isHighlighted) {
          targetEmissiveColor.set(preset.emissiveColor);
        } else {
          targetEmissiveColor.set("#000000");
        }
        kMat.emissive.lerp(targetEmissiveColor, ease);

        const targetIntensity = isStep1Toggle
          ? toggleOn
            ? 0.48
            : 0.22
          : isPointer
            ? 0.34
            : isHighlighted
              ? preset.emissiveIntensity
              : 0;
        kMat.emissiveIntensity += (targetIntensity - kMat.emissiveIntensity) * ease;
      }
    }
  });

  return (
    <group ref={group} rotation={[0, -0.03, 0]} position={[0, 0, 0]}>
      <group rotation={[Math.PI / 2, 0, 0]}>
      <mesh geometry={shell} receiveShadow castShadow>
        <meshStandardMaterial ref={shellMatRef} color="#16191F" metalness={0.42} roughness={0.48} />
      </mesh>
      <mesh geometry={base} position={[0, -0.23, 0]}>
        <meshStandardMaterial ref={baseMatRef} color="#101318" metalness={0.48} roughness={0.46} />
      </mesh>
      <mesh geometry={face} position={[0, 0.12, 0]}>
        <meshStandardMaterial ref={faceMatRef} color="#1E232C" metalness={0.32} roughness={0.52} />
      </mesh>
      {textures.map((_, i) => {
        let texIndex = (i + preset.textureShift) % 15;
        if (activeStep === 1 && i === 7) {
          texIndex = toggleOn ? 7 : 11;
        }
        const texture = textures[texIndex];
        return (
          <group
            key={i}
            ref={(el) => {
              keyGroupRefs.current[i] = el;
            }}
            position={[(i % 5 - 2) * 1.13, 0.27, (Math.floor(i / 5) - 1) * 1.13]}
          >
            <mesh geometry={cap} castShadow>
              <meshStandardMaterial
                ref={(el) => {
                  keyMatRefs.current[i] = el;
                }}
                color="#151922"
                emissive="#000000"
                emissiveIntensity={0}
                metalness={0.32}
                roughness={0.52}
              />
            </mesh>
            <mesh position={[0, 0.162, 0]} rotation={[-Math.PI / 2, 0, 0]}>
              <planeGeometry args={[0.87, 0.86]} />
              <meshBasicMaterial map={texture} transparent toneMapped={false} />
            </mesh>
          </group>
        );
      })}
      </group>
    </group>
  );
}

function CameraRig() {
  const { camera, size } = useThree();

  useEffect(() => {
    if (!(camera instanceof PerspectiveCamera)) return;
    const aspect = Math.max(0.5, size.width / Math.max(1, size.height));
    const vFovRad = (camera.fov * Math.PI) / 180;
    const tanHalfFov = Math.tan(vFovRad / 2);

    // Near-frontal framing: fill ~87.5% of the column width with >= 5% margin on every edge
    const halfWidth = 3.03;
    const halfHeight = 2.04;
    const frontDepth = 0.2;
    const targetFill = 0.878;
    const distX = frontDepth + halfWidth / (targetFill * tanHalfFov * aspect);
    const distY = frontDepth + halfHeight / (targetFill * tanHalfFov);
    const dist = Math.max(distX, distY);

    camera.position.set(
      0,
      Math.sin(CAMERA_ELEVATION_RAD) * dist,
      Math.cos(CAMERA_ELEVATION_RAD) * dist,
    );
    camera.lookAt(0, 0.04, 0);
    camera.updateProjectionMatrix();
  }, [camera, size.width, size.height]);

  return null;
}

export default function DeckScene({
  label = "Illustration 3D du FIFINE D6",
  activeStep = 0,
  paused = false,
}: {
  label?: string;
  activeStep?: StoryStepIndex;
  paused?: boolean;
}) {
  return (
    <Canvas
      aria-label={label}
      role="img"
      frameloop={paused ? "demand" : "always"}
      dpr={[1, 1.6]}
      camera={{ position: [0, 2.5, 11.8], fov: 30, near: 0.1, far: 60 }}
      gl={{ antialias: true, alpha: true, preserveDrawingBuffer: true, powerPreference: "low-power" }}
      style={{ width: "100%", height: "100%" }}
    >
      <CameraRig />
      <ambientLight intensity={1.35} />
      <hemisphereLight args={["#E8EEF6", "#0B0F17", 1.4]} />
      <directionalLight position={[-3, 6, 8]} intensity={2.2} color="#F5F7FA" />
      <directionalLight position={[4, -2, 6]} intensity={0.95} color="#D8E0EB" />
      <Hardware activeStep={activeStep} />
    </Canvas>
  );
}
