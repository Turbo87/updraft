# Flight setup

Status: Current behavior

The load is the [second person](../../CONTEXT.md) and the baggage on board. It is a part of
the [values of the day](settings.md#values-of-the-day). The mass of the pilot belongs to
the [pilot](pilot.md), because it is the same in each aircraft.

## Load

- **Second person:** only with two seats. A new second person has the usual mass from the
  [page of the pilot](pilot.md). The pilot can change the mass for one flight.
- **Seat of the pilot:** only with tandem seats. With the pilot in the rear seat, a second
  person is always on board. Without a second person, the pilot has the front seat. The
  seat does not change the takeoff mass.
- **Baggage:** zero at first.

A change of the aircraft or its [seats](aircraft.md#seats) keeps the load that fits, without
a question. Without a second seat, the second person is lost and does not come back after a
change back. Seats that are not known count as one seat.

## Takeoff mass

The takeoff mass is the sum of these masses:

- The empty mass of the active configuration
- The pilot and the second person
- The baggage
- The water, at 1 kg per litre

The takeoff mass follows the water, so it decreases during a [water
dump](flight-view.md#water-dump).

Updraft knows the takeoff mass only with an [empty mass](aircraft.md#masses). Without it,
Updraft uses the reference mass of the polar plus the water for all calculations. The load
then has no effect.

The polar at this mass gives netto, the arrival heights, and the figures of the
[performance sheet](flight-view.md#performance-sheet).

## Ownership and updates

The core owns the load and calculates the takeoff mass. The `load` topic publishes the load
and the takeoff mass with the mass of each part.
