# Flight setup

Status: Current behavior

The Main Menu opens the flight setup at `/flight-setup`. The page shows the current values
of the active aircraft and opens one page for each part:

- The aircraft with its configuration opens the [aircraft list](aircraft.md#aircraft-list).
- The [crew and the baggage](#crew-and-baggage)
- The [water](#water), only if the active configuration has tanks
- The [fuel](#fuel), only if the aircraft has a petrol or jet engine
- The [equipment and the trim ballast](#equipment-and-ballast), only if the aircraft has
  them

## Takeoff mass card

Each page starts with a card that shows the takeoff mass against the maximum takeoff mass.
A bar has one color each for the empty aircraft, the equipment with the trim ballast, the
crew, the baggage, the fuel, and the water. The card also shows the wing loading. A tap on the card
lists each mass with its color.

The masses on the card are rounded to full kilograms or pounds. The difference to the
maximum uses the rounded numbers.

A takeoff mass above the maximum causes a warning on the card and in the Main Menu. It does
not block the pilot. Without a maximum takeoff mass, the card shows only the mass.

The list of the masses also shows the [center of gravity](#center-of-gravity). When values
are missing, each one opens the page that changes it. Back returns to the flight setup. An
aircraft outside the limits causes a warning on the card, but not in the Main Menu. With
missing values, the card says nothing.

With the [typical empty mass](aircraft.md#masses) of the preset, the takeoff mass is an
estimate. Only the list of the masses asks the pilot to check the value. It has a button for
the mass from the weighing report.

Without an empty mass, the card says that the takeoff mass is not
known. It shows no wing loading, because this value does not follow the crew and the
baggage. A button opens the page with the masses of the active configuration. Back returns
to the flight setup.

## Crew and baggage

The page at `/flight-setup/crew` depends on the [seats](aircraft.md#seats):

- **Where do you sit?** only with tandem seats.
- **Second person on board:** only with two seats, and only if the pilot does not have the
  rear seat.
- **Your mass:** the same value as on the [page of the pilot](pilot.md). A change here also
  changes it for all other aircraft.
- **Second person:** only if this person is on board.
- **Baggage**

Each mass has a button on each side that changes it by 1 kg or 2 lb. The pilot can also
type the mass. Updraft saves each change immediately, or when the pilot leaves the field.

## Water

The page at `/flight-setup/water` has the same bars as the [performance
sheet](flight-view.md#performance-sheet), but it always shows each tank with its buttons.
The bar for the total shows only with two or more tanks. The page has no button for the
water dump.

## Fuel

The page at `/flight-setup/fuel` has a bar for the fuel, up to the [fuel
capacity](aircraft.md#engine) of the aircraft. The buttons on each side work like the
ones [for a water tank](flight-view.md#performance-sheet). Updraft saves each change
immediately.

Fuel is not a value of the day, because it usually changes only when the engine runs or the
pilot refuels. Updraft stores the fuel on board with each aircraft, like the [equipment on
board](aircraft.md#items-on-board). It is zero at first. A restart, a new flight, and a
change of the aircraft do not change it. Updraft does not reduce the fuel while the engine
runs.

The aircraft never has more fuel than its capacity. Without a petrol or jet engine, or
without a known capacity, it has no fuel.

While the fuel capacity is not known, the first page shows "Capacity not set". The page for
the fuel then has no bar, but a button that opens the page with the [fuel
capacity](aircraft.md#engine). Back returns to the page for the fuel.

## Equipment and ballast

The page at `/flight-setup/equipment` has a switch for each item of
[equipment](aircraft.md#equipment-and-ballast). It has two buttons for each trim ballast,
which add or remove one piece, up to the maximum mass. Updraft saves each change
immediately. With only equipment or only trim ballast, the page has the name of this part.

The equipment and the trim ballast on board [belong to the
aircraft](aircraft.md#items-on-board). They are not values of the day.

## Load

The load is the [second person](../../CONTEXT.md) and the baggage. It is not a value of the
day, because it usually stays the same between flights. Updraft stores the load with each
aircraft, like the [equipment on board](aircraft.md#items-on-board). A restart, a new flight,
and a change of the aircraft do not change it. The mass of the pilot belongs to the
[pilot](pilot.md), because it is the same in each aircraft.

- **Second person:** only with two seats. A new second person has the usual mass from the
  [page of the pilot](pilot.md). The pilot can change the mass in this aircraft.
- **Seat of the pilot:** only with tandem seats. With the pilot in the rear seat, a second
  person is always on board. Without a second person, the pilot has the front seat. The
  seat does not change the takeoff mass.
- **Baggage:** zero at first.

A change of the [seats](aircraft.md#seats) keeps the load that fits, without a question.
Without a second seat, the second person is lost and does not come back after a change back.
Seats that are not known count as one seat.

## Takeoff mass

The takeoff mass is the sum of these masses:

- The empty mass of the active configuration
- The removable equipment on board
- The pieces of trim ballast on board
- The pilot and the second person
- The baggage
- The fuel, at 0.76 kg per litre of petrol or 0.8 kg per litre of jet fuel
- The water, at 1 kg per litre

The takeoff mass follows the water, so it decreases during a [water
dump](flight-view.md#water-dump).

Updraft knows the takeoff mass only with an empty mass, which the pilot entered or the
preset supplies. Some presets and an aircraft without a preset have none. Without it,
Updraft uses the reference mass of the polar plus the water for all calculations. The load,
the equipment, and the trim ballast then have no effect.

The polar at this mass gives netto, the arrival heights, and the figures of the
[performance sheet](flight-view.md#performance-sheet).

## Center of gravity

The center of gravity is the mean [arm](../../CONTEXT.md) of all parts of the takeoff mass,
weighted by their masses. The [limits](aircraft.md#center-of-gravity) of the active
configuration say where it must be. The result is for information only. The flight manual
has priority.

Updraft calculates the center of gravity only with an empty mass, the limits, and the arm
of each part on board. Otherwise, it names the missing values. A result without one part can
look safe and be wrong. The typical empty mass of a preset is sufficient, but then the result
is an estimate, like the takeoff mass.

The aircraft can be outside the limits for these reasons:

- The center of gravity is too far forward or too far aft.
- The mass is higher than the highest mass of the limits. Limits for all masses end at the
  maximum takeoff mass.

Limits between two masses are interpolated. Below the lowest mass of the limits, the limits
of this mass are valid.

The limits can have a [caution zone](aircraft.md#center-of-gravity) in front of the aft limit.
Its start is interpolated like the limits. Toward a mass without a zone, the zone gets smaller
and ends at the aft limit. Only the details say that a point is in this zone. The card does
not say it, because many pilots fly near the aft limit on purpose.

### Result

The result has a row for the current point and, with water that the pilot can dump in
flight, a row for the point [after the dump](#water-dump). Each row shows the arm, the
position between the limits, and the status: within the limits, in the caution zone, or the
violated limit. The forward limit is 0 %, and the aft limit is 100 %.

A chart shows the mass over the arm, with the limits, the caution zone, and both points, also
when they are outside the limits. Lines lead from the current point to its mass and its arm
on the axes.

### Water dump

A dump of the water moves the center of gravity, often to the rear. An aircraft that is
within the limits for the takeoff can therefore be outside the limits later. Updraft also
calculates the center of gravity after a complete dump, while the aircraft has water that
the pilot can dump in flight. Water in all other tanks stays on board.

The path to this point depends on the dump time of each tank. For example, a small tail tank
that is empty first moves the center of gravity forward for a short time. Updraft checks the
limits of the arm on the complete path. It uses the same constant rates as the [water
dump](flight-view.md#water-dump). While the dump time of a tank with water is not known,
Updraft checks only the end.

The chart shows this path as a line to the point after the dump. Without a known path, it
shows only the point. When the status on the path is worse than the status at both ends, the
row for the point after the dump also names it.

## Ownership and updates

The core owns the load and calculates the takeoff mass and the center of gravity. The `load`
topic publishes the load and the takeoff mass with the mass of each part and the center of
gravity.
