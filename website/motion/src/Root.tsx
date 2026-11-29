import React from "react";
import { Composition } from "remotion";
import { HeroMotion, type HeroMotionProps } from "./HeroMotion";

export const FPS = 30;
export const DURATION_IN_FRAMES = 1228;
export const WIDTH = 1600;
export const HEIGHT = 1000;

export const RemotionRoot: React.FC = () => {
  return (
    <>
      <Composition
        id="NovyDeckHeroMotion"
        component={HeroMotion}
        durationInFrames={DURATION_IN_FRAMES}
        fps={FPS}
        width={WIDTH}
        height={HEIGHT}
        defaultProps={{
          locale: "fr",
        } satisfies HeroMotionProps}
      />
    </>
  );
};
