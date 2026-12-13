# ricemath-ht-conv

@@LANGS@@

## In plain words

This library helps you find out how well heat moves between a surface and a fluid. A fluid is a gas or a liquid, such as air or water. Heat moves by "convection" when the fluid flows past the surface. Engineers need this number to size a heater, a cooler or a pipe. This library gives one number for each case: flow in a tube, flow over a plate, a cylinder or a sphere, and warm air in a closed box. For example, you can ask how well water at 50 000 Reynolds number and Prandtl number 3 takes heat from a smooth tube wall. The library answers 226.25 (the Nusselt number). You then turn that number into a heat transfer coefficient with one short multiplication.

## Words to know

- **Heat transfer coefficient:** how much heat passes through each square metre of surface for each degree of temperature difference.
- **Nusselt number (Nu):** the heat transfer coefficient, made dimensionless. It is the coefficient times a length, divided by the conductivity of the fluid.
- **Dimensionless:** a number with no unit. All inputs and results of this library are dimensionless, unless a function says otherwise.
- **Reynolds number (Re):** a number that tells how fast and how rough the flow is. It is velocity times length divided by the kinematic viscosity.
- **Prandtl number (Pr):** a property of the fluid. It compares how fast the fluid spreads momentum with how fast it spreads heat.
- **Rayleigh number (Ra):** a number that tells how strong the natural flow is, when warm fluid rises by itself.
- **Péclet number (Pe):** the Reynolds number times the Prandtl number.
- **Laminar flow:** smooth flow in neat layers.
- **Turbulent flow:** rough flow with swirls and mixing.
- **Natural convection:** flow that starts only because warm fluid is lighter than cold fluid.
- **Forced convection:** flow that a fan or a pump drives.
- **Viscosity:** how thick the fluid is. Honey has a high viscosity.
- **Viscosity ratio:** the viscosity of the bulk fluid divided by the viscosity at the wall (or the other way round, as each function says).
- **Darcy friction factor:** a number for the pressure loss in a pipe. Do not mix it with the Fanning factor, which is four times smaller.
- **Boundary layer:** the thin layer of fluid next to a surface, where the speed and the temperature change.
- **Film temperature:** the mean of the wall temperature and the fluid temperature.
- **Aspect ratio:** the height of a shape divided by its width or gap.
- **Validity range:** the range of inputs where the formula is known to be good.
- **Range flag:** the name of the first input outside the validity range. The function still gives a value, but you should not trust it.
- **Estimate:** the result type. It holds the value and the range flag. Call `in_range()` to see if all inputs were in range. Call `checked()` to get the value or an error.
- **Error:** the reason why a function gave no value. It is `InvalidInput` (a bad input), `NoValue` (the formula has no usable answer) or `OutOfRange` (only from `checked()`).

All functions work with `f32` and `f64` numbers. A function gives the same result on every platform.

## Forced convection in a tube, turbulent flow

### dittus_boelter_nusselt

**In plain words:** Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.

**Inputs:**
- `re`: Reynolds number of the flow, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number of the fluid. Must be finite and greater than 0. Good range: 0.6 to 160.
- `heat_flow`: `HeatFlow::ToFluid` if the wall heats the fluid, or `HeatFlow::FromFluid` if the fluid is cooled.

**Result:** An Estimate with the Nusselt number, based on the inner diameter.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when the result is not a finite positive number.

**Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power 0.4 (heating) or 0.3 (cooling).

### gnielinski_nusselt

**In plain words:** Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. It is more exact than a quick formula and it also works at lower flow speeds.

**Inputs:**
- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `fd`: Darcy friction factor of the tube (not the Fanning factor). Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0, or when `re` is 1 000 or less (then the formula gives no positive value).

**Method:** Uses the Gnielinski formula, which is built from the friction factor, the Reynolds number minus 1 000, and the Prandtl number.

### petukhov_friction_factor

**In plain words:** Tells you the Darcy friction factor of a smooth tube. Use it when you must give a friction factor to another function, for example `gnielinski_nusselt`.

**Inputs:**
- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 3 000 to 5 000 000.

**Result:** An Estimate with the Darcy friction factor (dimensionless).

**It fails when:** `re` is not finite or is not greater than 0, or when `re` is so small (about 8 or less) that the formula gives no positive value.

**Method:** Uses the Petukhov formula, one over the square of (0.790 times the natural logarithm of `re`, minus 1.64).

### sieder_tate_turbulent_nusselt

**In plain words:** Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.

**Inputs:**
- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number of the bulk fluid. Must be finite and greater than 0. Good range: 0.7 to 16 700.
- `viscosity_ratio`: viscosity of the bulk fluid divided by the viscosity at the wall. Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0.

**Method:** Multiplies 0.027, the Reynolds number to the power 0.8, the Prandtl number to the power one third and the viscosity ratio to the power 0.14.

### colburn_nusselt

**In plain words:** Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.

**Inputs:**
- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 or more.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.7 to 160.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0.

**Method:** Multiplies 0.023, the Reynolds number to the power 0.8 and the Prandtl number to the power one third.

### petukhov_nusselt

**In plain words:** Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.

**Inputs:**
- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 10 000 to 5 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.5 to 2 000.
- `fd`: Darcy friction factor (not the Fanning factor). Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `re`, `pr` or `fd` is not finite or is not greater than 0.

**Method:** Uses the Petukhov formula, which is built from the friction factor, the Reynolds number and the Prandtl number.

## Forced convection in a tube, smooth laminar flow

### hausen_nusselt

**In plain words:** Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.

**Inputs:**
- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 2 300 or less.
- `pr`: Prandtl number. Must be finite and greater than 0.
- `d_over_l`: inner diameter divided by tube length (both in the same unit). Must be finite and 0 or more. With 0 you get the long-tube value 3.66.

**Result:** An Estimate with the mean Nusselt number over the tube length.

**It fails when:** `re` or `pr` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0.

**Method:** Adds a correction for the entry length to the long-tube value 3.66, as in the Hausen formula.

### sieder_tate_laminar_nusselt

**In plain words:** Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. Use it for oils in short tubes.

**Inputs:**
- `re`: Reynolds number, based on the inner diameter. Must be finite and greater than 0. Good range: 2 300 or less.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.48 to 16 700.
- `d_over_l`: inner diameter divided by tube length. Must be finite and 0 or more.
- `viscosity_ratio`: bulk viscosity divided by wall viscosity. Must be finite and greater than 0. Good range: 0.0044 to 9.75.

**Result:** An Estimate with the mean Nusselt number over the tube length. The range flag `gz` shows when the flow is too close to fully developed for this formula.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0, or when `d_over_l` is not finite or is less than 0.

**Method:** Multiplies 1.86, the cube root of the product of Reynolds number, Prandtl number and `d_over_l`, and the viscosity ratio to the power 0.14.

## Forced convection over a flat plate

### flat_plate_laminar_local_nusselt

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the air or liquid flows over it in smooth layers. Use it for a spot, not for the whole plate.

**Inputs:**
- `re`: Reynolds number at the spot, based on the distance from the front edge of the plate. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An Estimate with the local Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0.

**Method:** Multiplies 0.332, the square root of the Reynolds number and the cube root of the Prandtl number.

### flat_plate_laminar_average_nusselt

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.

**Inputs:**
- `re`: Reynolds number based on the plate length. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 or more.

**Result:** An Estimate with the mean Nusselt number of the plate.

**It fails when:** `re` or `pr` is not finite or is not greater than 0.

**Method:** Multiplies 0.664, the square root of the Reynolds number and the cube root of the Prandtl number.

### flat_plate_turbulent_local_nusselt

**In plain words:** Tells you how well heat moves at one spot of a flat plate, when the flow there is rough. Use it for spots far from the front edge, or for fast flows.

**Inputs:**
- `re`: Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 to 100 000 000.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.

**Result:** An Estimate with the local Nusselt number.

**It fails when:** `re` or `pr` is not finite or is not greater than 0.

**Method:** Multiplies 0.0296, the Reynolds number to the power 0.8 and the cube root of the Prandtl number.

### flat_plate_mixed_average_nusselt

**In plain words:** Tells you the mean heat transfer of a whole flat plate, when the flow starts smooth and turns rough part of the way along. Use it for long plates.

**Inputs:**
- `re`: Reynolds number based on the plate length. Must be finite and greater than 0. Good range: from `re_c` up to 100 000 000.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: 0.6 to 60.
- `re_c`: Reynolds number where the flow turns rough. Must be finite and greater than 0. Often 500 000. Good range: 100 000 to 3 000 000.

**Result:** An Estimate with the mean Nusselt number of the plate.

**It fails when:** `re`, `pr` or `re_c` is not finite or is not greater than 0, or when `re` is far below `re_c` so that the formula gives no value.

**Method:** Joins the smooth part and the rough part of the plate with one formula for the mean.

### churchill_ozoe_flat_plate_local_nusselt

**In plain words:** Tells you how well heat moves at one spot of a flat plate in smooth flow, for any fluid. Use it for liquid metals and other fluids with a very low Prandtl number.

**Inputs:**
- `re`: Reynolds number at the spot, based on the distance from the front edge. Must be finite and greater than 0. Good range: 500 000 or less.
- `pr`: Prandtl number at the film temperature. Must be finite and greater than 0. Good range: `re` times `pr` must be 100 or more.

**Result:** An Estimate with the local Nusselt number. The range flag `pe` shows when `re` times `pr` is below 100.

**It fails when:** `re` or `pr` is not finite or is not greater than 0.

**Method:** Uses the Churchill and Ozoe formula, which fits all Prandtl numbers with one curve.

## Forced convection over a cylinder or a sphere

### churchill_bernstein_cylinder_nusselt

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.

**Inputs:**
- `re`: Reynolds number, based on the cylinder diameter. Must be finite and greater than 0.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: `re` times `pr` must be 0.2 or more.

**Result:** An Estimate with the mean Nusselt number. The range flag `pe` shows when `re` times `pr` is below 0.2.

**It fails when:** `re` or `pr` is not finite or is not greater than 0.

**Method:** Uses the Churchill and Bernstein formula, which fits all flow speeds with one curve.

### zukauskas_cylinder_nusselt

**In plain words:** Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.

**Inputs:**
- `re`: Reynolds number, based on the cylinder diameter. Must be finite and greater than 0. Good range: 1 to 1 000 000.
- `pr`: Prandtl number of the stream. Must be finite and greater than 0. Good range: 0.7 to 500.
- `pr_wall`: Prandtl number at the wall temperature. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `re`, `pr` or `pr_wall` is not finite or is not greater than 0.

**Method:** Multiplies a constant, a power of the Reynolds number and a power of the Prandtl number, taken from a table for the flow range, and a factor for `pr` over `pr_wall`.

### whitaker_sphere_nusselt

**In plain words:** Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.

**Inputs:**
- `re`: Reynolds number, based on the sphere diameter. Must be finite and greater than 0. Good range: 3.5 to 76 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.71 to 380.
- `viscosity_ratio`: viscosity of the stream divided by viscosity at the wall. Must be finite and greater than 0. Good range: 1 to 3.2.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `re`, `pr` or `viscosity_ratio` is not finite or is not greater than 0.

**Method:** Uses the Whitaker formula: 2 plus a sum of two powers of the Reynolds number, times a power of the Prandtl number and a power of the viscosity ratio.

## Forced convection over a bank of tubes

### zukauskas_tube_bank_nusselt

**In plain words:** Tells you how well heat moves in a bank of tubes with a fluid that flows across them. Use it for a heat exchanger with 20 rows or more.

**Inputs:**
- `layout`: `TubeLayout::Aligned` (tubes in straight lines) or `TubeLayout::Staggered` (tubes in a zigzag).
- `re`: Reynolds number, based on the tube diameter and the largest velocity in the bank. Must be finite and greater than 0. Good range: 10 to 2 000 000.
- `pr`: Prandtl number of the bulk fluid. Must be finite and greater than 0. Good range: 0.7 to 500.
- `pr_wall`: Prandtl number at the wall. Must be finite and greater than 0.
- `st_over_sl`: the pitch across the flow divided by the pitch along the flow. Must be finite and greater than 0. For aligned tubes, 0.7 or more.

**Result:** An Estimate with the mean Nusselt number for a bank of 20 rows or more.

**It fails when:** `re`, `pr`, `pr_wall` or `st_over_sl` is not finite or is not greater than 0, or when the result is not a finite positive number.

**Method:** Multiplies a constant and a power of the Reynolds number, taken from a table for the layout, by a power of the Prandtl number and a factor for `pr` over `pr_wall`.

### zukauskas_row_correction

**In plain words:** Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.

**Inputs:**
- `layout`: `TubeLayout::Aligned` or `TubeLayout::Staggered`.
- `rows`: the number of tube rows along the flow. A whole number, 1 or more. With 20 or more, the factor is 1.

**Result:** An Estimate with the factor (dimensionless, 1 or less). It has no range flag.

**It fails when:** `rows` is 0.

**Method:** Reads the factor from a table of row counts and interpolates in a straight line between the table points.

### tube_bank_max_velocity_ratio

**In plain words:** Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.

**Inputs:**
- `layout`: `TubeLayout::Aligned` or `TubeLayout::Staggered`.
- `st_over_d`: the pitch across the flow divided by the tube diameter. Must be finite and greater than 1.
- `longitudinal_pitch`: the pitch along the flow divided by the tube diameter. Must be finite and greater than 0. For a staggered bank, the diagonal pitch must also be greater than 1 tube diameter.

**Result:** An Estimate with the ratio of the largest speed to the approach speed (dimensionless). It has no range flag.

**It fails when:** `st_over_d` is not finite or is 1 or less, when `longitudinal_pitch` is not finite or is not greater than 0, or when the tubes of a staggered bank touch or overlap along the diagonal.

**Method:** Divides the pitch across the flow by the free gap, and for a staggered bank uses the smaller diagonal gap if it is the narrowest one.

## Natural convection on plates, cylinders and spheres

### churchill_chu_vertical_plate_nusselt

**In plain words:** Tells you how well heat moves between a tall wall and the still air or liquid next to it. Use it for a hot or cold wall, from a smooth to a rough flow.

**Inputs:**
- `ra`: Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 000 (10^12) or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0.

**Method:** Uses the Churchill and Chu formula, one curve for the whole range of Rayleigh numbers.

### churchill_chu_vertical_plate_laminar_nusselt

**In plain words:** Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.

**Inputs:**
- `ra`: Rayleigh number, based on the plate height and the film temperature. Must be finite and 0 or more. Good range: 1 000 000 000 (10^9) or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0.

**Method:** Uses the laminar form of the Churchill and Chu formula.

### churchill_chu_horizontal_cylinder_nusselt

**In plain words:** Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.

**Inputs:**
- `ra`: Rayleigh number, based on the cylinder diameter and the film temperature. Must be finite and 0 or more. Good range: 10^12 or less.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0.

**Method:** Uses the Churchill and Chu formula for a horizontal cylinder.

### churchill_sphere_natural_nusselt

**In plain words:** Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.

**Inputs:**
- `ra`: Rayleigh number, based on the sphere diameter and the film temperature. Must be finite and 0 or more. Good range: 10^11 or less.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.7 or more.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` is not finite or is not greater than 0.

**Method:** Uses the Churchill formula for a sphere: 2 plus a term in the Rayleigh number and the Prandtl number.

## Natural convection on a horizontal plate

### horizontal_plate_upper_hot_nusselt

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces up or the cold side faces down. Use it for a hot table top or a cold ceiling plate.

**Inputs:**
- `ra`: Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 10 000 to 10^11.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0.

**Method:** Uses one power law of the Rayleigh number for the smooth range and one for the rough range.

### horizontal_plate_lower_hot_nusselt

**In plain words:** Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.

**Inputs:**
- `ra`: Rayleigh number, based on the plate area divided by the plate perimeter. Must be finite and 0 or more. Good range: 100 000 to 10^10.

**Result:** An Estimate with the mean Nusselt number.

**It fails when:** `ra` is not finite or is less than 0.

**Method:** Multiplies a constant and the Rayleigh number to the power one fifth.

## Natural convection in a closed box

### hollands_horizontal_enclosure_nusselt

**In plain words:** Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.

**Inputs:**
- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 100 000 or less. Below about 1 708 the result is 1 (heat moves only by conduction).

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0.

**Method:** Uses the Hollands formula, a sum of terms in the Rayleigh number.

### globe_dropkin_horizontal_enclosure_nusselt

**In plain words:** Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.

**Inputs:**
- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 300 000 to 7 000 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or `pr` is not finite or is not greater than 0, or when `ra` is 0.

**Method:** Multiplies a constant, the Rayleigh number to the power 0.333 and the Prandtl number to the power 0.074.

### catton_vertical_enclosure_nusselt

**In plain words:** Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.

**Inputs:**
- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 10 000 000 000 (10^10) or less.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 0.001 to 100 000.
- `h_over_l`: height of the layer divided by the gap. Must be finite and greater than 0. Good range: 1 to 10.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` or `h_over_l` is not finite or is not greater than 0.

**Method:** Uses the Catton formula, which joins a low-flow and a high-flow form.

### macgregor_emery_vertical_enclosure_nusselt

**In plain words:** Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.

**Inputs:**
- `ra`: Rayleigh number, based on the gap between the plates. Must be finite and 0 or more. Good range: 10 000 to 10 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0. Good range: 1 to 20 000.
- `h_over_l`: height of the layer divided by the gap. Must be finite and greater than 0. Good range: 10 to 40.

**Result:** An Estimate with the Nusselt number.

**It fails when:** `ra` is not finite or is less than 0, or when `pr` or `h_over_l` is not finite or is not greater than 0.

**Method:** Multiplies a constant, a power of the Rayleigh number, a power of the Prandtl number and a power of the height over gap.

## Natural convection between round shells

### concentric_cylinders_conductivity_ratio

**In plain words:** Tells you how much better a fluid moves heat in the gap between two pipes, one inside the other, than a still solid would. Use it for an insulated pipe with a gap. The answer is the ratio of the effective conductivity to the real conductivity.

**Inputs:**
- `ra`: Rayleigh number, based on the gap width. Must be finite and 0 or more. Good range: 100 to 10 000 000.
- `pr`: Prandtl number. Must be finite and greater than 0.
- `diameter_ratio`: outer diameter divided by inner diameter. Must be finite and greater than 1.

**Result:** An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless, 1 or more).

**It fails when:** `ra` is not finite or is less than 0, or when `pr` or `diameter_ratio` is not finite or is out of its allowed range.

**Method:** Uses the Raithby and Hollands formula for the gap between cylinders.

### concentric_spheres_conductivity_ratio

**In plain words:** Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than a still solid would. Use it for a tank within a tank. The answer is the ratio of the effective conductivity to the real conductivity.

**Inputs:**
- `ra`: Rayleigh number, based on the gap width. Must be finite and 0 or more. Good range: 100 to 10 000.
- `pr`: Prandtl number. Must be finite and greater than 0.
- `diameter_ratio`: outer diameter divided by inner diameter. Must be finite and greater than 1.

**Result:** An Estimate with the ratio of the effective conductivity to the fluid conductivity (dimensionless, 1 or more).

**It fails when:** `ra` is not finite or is less than 0, or when `pr` or `diameter_ratio` is not finite or is out of its allowed range.

**Method:** Uses the Raithby and Hollands formula for the gap between spheres.

@@FOOTER@@

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
