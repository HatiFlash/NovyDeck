"use client";

import { useEffect, useMemo, useRef, useState } from "react";
import { Canvas, useFrame, useLoader } from "@react-three/fiber";
import { Group, LinearFilter, SRGBColorSpace, TextureLoader } from "three";
import { RoundedBoxGeometry } from "three/addons/geometries/RoundedBoxGeometry.js";

// Geometry is adapted from NovyDeck's own Remotion Deck3D scene, not a third-party model.
const shell = new RoundedBoxGeometry(5.94, 0.36, 3.9, 6, 0.30);
const base = new RoundedBoxGeometry(6.02, 0.10, 3.98, 6, 0.33);
const face = new RoundedBoxGeometry(5.78, 0.04, 3.72, 4, 0.22);
const cap = new RoundedBoxGeometry(1.035, 0.31, 1.02, 4, 0.12);
const keys = Array.from({ length: 15 }, (_, i) => `assets/key-${String(i).padStart(2, "0")}.webp`);

function Hardware() {
  const group = useRef<Group>(null);
  const [lit, setLit] = useState(0);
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

  useEffect(() => {
    const preference = window.matchMedia("(prefers-reduced-motion: reduce)");
    const updatePreference = () => { reduced.current = preference.matches; };
    const onPointer = (event: Event) => {
      const { x, y } = (event as CustomEvent<{ x: number; y: number }>).detail;
      target.current.x = x;
      target.current.y = y;
      setLit(Math.max(0, Math.min(14, Math.floor((x + .5) * 5) + Math.floor((y + .5) * 3) * 5)));
    };
    updatePreference();
    preference.addEventListener("change", updatePreference);
    window.addEventListener("novydeck:hero-pointer", onPointer);
    return () => {
      preference.removeEventListener("change", updatePreference);
      window.removeEventListener("novydeck:hero-pointer", onPointer);
    };
  }, []);

  useFrame(({ clock }, delta) => {
    if (!group.current) return;
    const t = target.current;
    const quiet = reduced.current;
    const idle = quiet ? 0 : Math.sin(clock.elapsedTime * 0.5) * 0.035;
    const ease = 1 - Math.exp(-Math.min(delta, 0.05) * (quiet ? 12 : 5));
    group.current.rotation.x += (-0.11 + t.y * 0.14 - group.current.rotation.x) * ease;
    group.current.rotation.y += (-0.32 + t.x * 0.34 + idle - group.current.rotation.y) * ease;
    group.current.rotation.z += (-0.04 + t.x * 0.06 - group.current.rotation.z) * ease;
    group.current.position.y += ((quiet ? 0.42 : 0.42 + Math.sin(clock.elapsedTime * 0.7) * 0.04) - group.current.position.y) * ease;
  });

  return (
    <group ref={group} rotation={[-0.11, -0.32, -0.04]} position={[0.16, 0.42, 0]}>
      <mesh geometry={shell} receiveShadow castShadow>
        <meshStandardMaterial color="#16191F" metalness={0.45} roughness={0.52} />
      </mesh>
      <mesh geometry={base} position={[0, -0.23, 0]}>
        <meshStandardMaterial color="#101318" metalness={0.5} roughness={0.48} />
      </mesh>
      <mesh geometry={face} position={[0, 0.12, 0]}>
        <meshStandardMaterial color="#1E232C" metalness={0.35} roughness={0.55} />
      </mesh>
      {textures.map((texture, i) => (
        <group key={i} position={[(i % 5 - 2) * 1.13, 0.27, (Math.floor(i / 5) - 1) * 1.13]}>
          <mesh geometry={cap} castShadow>
            <meshStandardMaterial
              color={i === lit ? "#252D3D" : "#151922"}
              emissive={i === lit ? "#3478F6" : "#000000"}
              emissiveIntensity={i === lit ? 0.28 : 0}
              metalness={0.32}
              roughness={0.52}
            />
          </mesh>
          <mesh position={[0, 0.162, 0]} rotation={[-Math.PI / 2, 0, 0]}>
            <planeGeometry args={[0.87, 0.86]} />
            <meshBasicMaterial map={texture} transparent toneMapped={false} />
          </mesh>
        </group>
      ))}
    </group>
  );
}

export default function DeckScene({ label = "Illustration 3D du FIFINE D6" }: { label?: string }) {
  return (
    <Canvas
      aria-label={label}
      role="img"
      frameloop="always"
      dpr={[1, 1.6]}
      camera={{ position: [0, 4.4, 7.15], fov: 34, near: 0.1, far: 50 }}
      gl={{ antialias: true, alpha: true, powerPreference: "low-power" }}
      style={{ width: "100%", height: "100%" }}
    >
      <ambientLight intensity={1.35} />
      <hemisphereLight args={["#E8EEF6", "#0B0F17", 1.4]} />
      <directionalLight position={[-3, 7, 6]} intensity={2.4} color="#F5F7FA" />
      <directionalLight position={[4, 4, -4]} intensity={0.85} color="#D8E0EB" />
      <Hardware />
    </Canvas>
  );
}
