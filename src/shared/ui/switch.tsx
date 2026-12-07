import { cn } from "cn";
import { Switch as SwitchPrimitive } from "radix-ui";
import type * as React from "react";

// Interrupteur accessible (`role="switch"`, `aria-checked`, Espace et Entrée) fourni par `radix-ui`.
// Les couleurs viennent des variables de l'identité visuelle de Wouzz.
function Switch({
  className,
  ...props
}: React.ComponentProps<typeof SwitchPrimitive.Root>) {
  return (
    <SwitchPrimitive.Root
      data-slot="switch"
      className={cn(
        "peer inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full border border-transparent bg-(--contour) transition-colors duration-(--duree-rapide) ease-(--courbe-entree) outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus) disabled:cursor-not-allowed disabled:opacity-50 data-[state=checked]:bg-(--accent)",
        className,
      )}
      {...props}
    >
      <SwitchPrimitive.Thumb
        data-slot="switch-thumb"
        className="pointer-events-none block size-5 translate-x-0.5 rounded-full bg-(--texte-sur-accent) transition-transform duration-(--duree-rapide) ease-(--courbe-entree) data-[state=checked]:translate-x-[1.375rem]"
      />
    </SwitchPrimitive.Root>
  );
}

export { Switch };
