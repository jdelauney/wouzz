import { cn } from "cn";
import { Slider as SliderPrimitive } from "radix-ui";
import type * as React from "react";

// Curseur à une poignée, accessible (`role="slider"`, flèches, Début, Fin, PageHaut, PageBas) fourni par
// `radix-ui`. Les couleurs viennent des variables de l'identité visuelle de Wouzz ; la zone fait au
// moins 44 px de haut pour se saisir facilement. Le nom et la valeur lue (« 42 px ») vont sur la poignée,
// où Radix pose le rôle `slider`.
type SliderProps = React.ComponentProps<typeof SliderPrimitive.Root> & {
  label: string;
  valueText?: string;
};

function Slider({ className, label, valueText, ...props }: SliderProps) {
  return (
    <SliderPrimitive.Root
      data-slot="slider"
      className={cn(
        "relative flex h-(--cible) w-full touch-none items-center select-none data-[disabled]:opacity-50",
        className,
      )}
      {...props}
    >
      <SliderPrimitive.Track
        data-slot="slider-track"
        className="relative h-1.5 w-full grow overflow-hidden rounded-full bg-(--filet)"
      >
        <SliderPrimitive.Range
          data-slot="slider-range"
          className="absolute h-full bg-(--accent)"
        />
      </SliderPrimitive.Track>
      <SliderPrimitive.Thumb
        data-slot="slider-thumb"
        aria-label={label}
        aria-valuetext={valueText}
        className="block size-4 shrink-0 cursor-pointer rounded-full border border-(--accent) bg-(--texte) outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus)"
      />
    </SliderPrimitive.Root>
  );
}

export { Slider };
