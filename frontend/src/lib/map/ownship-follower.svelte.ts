import type { MapState } from '#lib/map-state.svelte.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { GroundMotion } from './dead-reckoning';

import { untrack } from 'svelte';

import { DEAD_RECKONING_LIMIT_SECONDS, deadReckon } from './dead-reckoning';
import { positionCoordinates } from './ownship';

const RETURN_DURATION_MS = 300;

/** The first and the last zoom of an animation. */
type ZoomChange = { from: number; to: number };
type OwnshipSymbol = { position: LatLon; trackDegrees: number | null };
type ReceivedOwnship = OwnshipSymbol & { motion: GroundMotion | null; receivedAt: number };

type Inputs = {
  mapState: () => MapState;
  /** The received position, or `null` without a position. */
  position: () => LatLon | null;
  /** The received track in degrees, or `null` without a track. */
  trackDegrees: () => number | null;
  /** The motion for dead reckoning, or `null` when the symbol must stay at its position. */
  motion: () => GroundMotion | null;
  /** Whether the symbol stays at received positions, independent of `motion`. */
  held: () => boolean;
};

/**
 * Moves the ownship symbol between received positions, and the camera in follow mode.
 *
 * Both move in the same animation frame, so that the symbol stays at the center of the map.
 *
 * Call this function while a component initializes. Its effects stop with the component.
 */
export function createOwnshipFollower(inputs: Inputs) {
  let mapState = $derived(inputs.mapState());
  let map = $derived(mapState.map);
  let position = $derived(inputs.position());
  let trackDegrees = $derived(inputs.trackDegrees());
  let motion = $derived(inputs.motion());
  let held = $derived(inputs.held());

  /** The latest received ownship position and its frontend receive time. */
  let received: ReceivedOwnship | null = null;
  /** The time from which the symbol stays at received positions, or `null` with dead reckoning. */
  let heldAt: number | null = null;
  /** The dead-reckoned ownship that the map shows. */
  let displayed = $state.raw<OwnshipSymbol | null>(null);
  /** The start of the Return to position ease. */
  let returning: { center: LatLon; zoom: ZoomChange | null; startedAt: number } | null = null;
  let frame: number | undefined;

  // Dead reckoning uses the mode clock, so the time without it does not count.
  // This runs before `receive()`, so it never moves the receive time of a newer position.
  $effect(() => {
    let now = performance.now();
    if (held) heldAt = now;
    else if (heldAt !== null) {
      if (received) received.receivedAt += now - Math.max(heldAt, received.receivedAt);
      heldAt = null;
    }
    untrack(requestFrame);
  });

  // Dead reckoning starts at the receive time, because the frontend clock
  // and the GPS clock are not synchronized.
  $effect(() => {
    let update = position && { position, trackDegrees, motion };
    untrack(() => receive(update));
  });

  $effect(() => {
    if (!map) return;
    // Zoom keeps the ownship at the center while the map follows it.
    let options = mapState.followMode ? { around: 'center' as const } : undefined;
    // `enable()` keeps the options of an enabled scroll zoom.
    map.scrollZoom.disable();
    map.scrollZoom.enable(options);
    map.touchZoomRotate.enable(options);
    untrack(requestFrame);
  });

  // Each change to follow mode eases back to the ownship.
  let following = untrack(() => mapState.followMode);
  $effect(() => {
    let followMode = mapState.followMode;
    untrack(() => {
      if (followMode && !following) startReturn();
      following = followMode;
    });
  });

  $effect(() => () => {
    if (frame !== undefined) cancelAnimationFrame(frame);
  });

  /**
   * Starts dead reckoning from a new position.
   *
   * Other changes only update a symbol that does not move, so that the
   * symbol keeps its dead-reckoned position until the next position.
   *
   * The next animation frame moves the symbol, together with the camera.
   */
  function receive(update: Omit<ReceivedOwnship, 'receivedAt'> | null) {
    if (!update) {
      received = displayed = null;
      return;
    }
    let { latitudeDegrees, longitudeDegrees } = update.position;
    let moved =
      received?.position.latitudeDegrees !== latitudeDegrees ||
      received.position.longitudeDegrees !== longitudeDegrees;
    if (!moved && received?.motion) return;

    received = { ...update, receivedAt: performance.now() };
    requestFrame();
  }

  function requestFrame() {
    frame ??= requestAnimationFrame(renderFrame);
  }

  /** Advances the ownship and the following camera, and requests the next frame while either moves. */
  function renderFrame() {
    frame = undefined;
    if (!received) return;

    let now = performance.now();
    let elapsedSeconds = (now - received.receivedAt) / 1000;
    let motion = heldAt === null ? received.motion : null;
    let next = motion
      ? deadReckon(received.position, motion, elapsedSeconds)
      : { position: received.position, trackDegrees: received.trackDegrees };
    if (
      next.position.latitudeDegrees !== displayed?.position.latitudeDegrees ||
      next.position.longitudeDegrees !== displayed.position.longitudeDegrees ||
      next.trackDegrees !== displayed.trackDegrees
    ) {
      displayed = { position: next.position, trackDegrees: next.trackDegrees };
    }

    let reckoning = motion !== null && elapsedSeconds < DEAD_RECKONING_LIMIT_SECONDS;
    if (follow(next.position, now) || reckoning) requestFrame();
  }

  /**
   * Centers the map on the ownship and returns whether the camera needs more frames.
   *
   * `jumpTo()` stops inertia and other animations, so the camera waits for their
   * end. It also waits during a drag, because a drag turns follow mode off.
   */
  function follow(ownship: LatLon, now: number): boolean {
    if (!map || !mapState.followMode) return false;
    if (map.isMoving()) {
      // A zoom by the user replaces the zoom of the return.
      if (returning) returning.zoom = null;
      let gestures = [map.scrollZoom, map.touchZoomRotate, map.dragRotate, map.touchPitch];
      if (!gestures.some((gesture) => gesture.isActive())) return true;
    }

    let center = ownship;
    let zoom = returning?.zoom?.to;
    let progress = returning ? (now - returning.startedAt) / RETURN_DURATION_MS : 1;
    if (returning && progress < 1) {
      let eased = 1 - (1 - progress) ** 3;
      let { latitudeDegrees, longitudeDegrees } = returning.center;
      if (returning.zoom) {
        zoom = returning.zoom.from + (returning.zoom.to - returning.zoom.from) * eased;
      }
      center = {
        latitudeDegrees: latitudeDegrees + (ownship.latitudeDegrees - latitudeDegrees) * eased,
        longitudeDegrees: longitudeDegrees + (ownship.longitudeDegrees - longitudeDegrees) * eased,
      };
    } else {
      returning = null;
    }

    let current = map.getCenter();
    if (
      current.lat !== center.latitudeDegrees ||
      current.lng !== center.longitudeDegrees ||
      (zoom !== undefined && map.getZoom() !== zoom)
    ) {
      map.jumpTo({ center: positionCoordinates(center), zoom });
    }
    return returning !== null;
  }

  /** Starts the Return to position ease from the current camera center. */
  function startReturn() {
    let zoom = mapState.returnZoom;
    mapState.returnZoom = null;
    // Without a position, the animation of a closing map inspector restores the zoom.
    if (received || zoom === null) map?.stop();
    returning =
      map && received
        ? {
            center: {
              latitudeDegrees: map.getCenter().lat,
              longitudeDegrees: map.getCenter().lng,
            },
            zoom: zoom === null ? null : { from: map.getZoom(), to: zoom },
            startedAt: performance.now(),
          }
        : null;
    requestFrame();
  }

  return {
    /** The ownship symbol to draw, or `null` without a position. */
    get displayed() {
      return displayed;
    },
    /** Moves the symbol and the camera in the next animation frame. Call it after a camera movement. */
    requestFrame,
  };
}
