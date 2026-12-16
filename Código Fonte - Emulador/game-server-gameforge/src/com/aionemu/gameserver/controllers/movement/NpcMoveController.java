package com.aionemu.gameserver.controllers.movement;

import java.util.LinkedList;
import java.util.List;
import java.util.concurrent.atomic.AtomicReference;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.ai.AILogger;
import com.aionemu.gameserver.ai.AIState;
import com.aionemu.gameserver.ai.AISubState;
import com.aionemu.gameserver.ai.NpcAI;
import com.aionemu.gameserver.ai.handler.TargetEventHandler;
import com.aionemu.gameserver.ai.manager.WalkManager;
import com.aionemu.gameserver.configs.main.GeoDataConfig;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.geoEngine.collision.IgnoreProperties;
import com.aionemu.gameserver.model.gameobjects.Creature;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.VisibleObject;
import com.aionemu.gameserver.model.gameobjects.state.CreatureState;
import com.aionemu.gameserver.model.geometry.Point3D;
import com.aionemu.gameserver.model.stats.calc.Stat2;
import com.aionemu.gameserver.model.templates.spawns.SpawnTemplate;
import com.aionemu.gameserver.model.templates.walker.RouteStep;
import com.aionemu.gameserver.model.templates.walker.WalkerTemplate;
import com.aionemu.gameserver.model.templates.walker.WalkerTemplate.LoopType;
import com.aionemu.gameserver.model.templates.zone.Point2D;
import com.aionemu.gameserver.network.aion.serverpackets.SM_MOVE;
import com.aionemu.gameserver.spawnengine.WalkerFormator;
import com.aionemu.gameserver.spawnengine.WalkerGroup;
import com.aionemu.gameserver.spawnengine.WalkerGroupType;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.utils.PositionUtil;
import com.aionemu.gameserver.world.World;
import com.aionemu.gameserver.world.geo.GeoService;

/**
 * @author Lost Academy Team & Durak
 */
public class NpcMoveController extends CreatureMoveController<Npc> {

	private static final Logger log = LoggerFactory.getLogger(NpcMoveController.class);
	private static final float MOVE_OFFSET = 0.05f;
	private static final float ARRIVAL_MAX_Z_DIFF = 1.5f;
	// destino de moveToLocation já ajustado ao piso do geo (consulta uma vez por destino)
	private float pisoOrigemX = Float.NaN, pisoOrigemY = Float.NaN, pisoOrigemZ = Float.NaN, pisoAnchorOwnerZ = Float.NaN, pisoZ;
	private static final int MAX_GEO_POINT_DISTANCE = 5;

	private Destination destination = Destination.TARGET_OBJECT;

	private float pointX;
	private float pointY;
	private float pointZ;
	private boolean nextPointFromGeo;
	private boolean isStop;

	private LinkedList<Point3D> lastSteps;

	private WalkerTemplate walkerTemplate;
	private RouteStep currentStep;

	/**
	 * Estado imutável da rota BANV v2 em cache.
	 *
	 * Encapsula path + index num objeto único trocado atomicamente via AtomicReference,
	 * eliminando a race condition entre clearCachedPath() e moveToDestination().
	 */
	private static final class PathState {
		final float[][] path;
		final int index;

		PathState(float[][] path, int index) {
			this.path = path;
			this.index = index;
		}

		/** Retorna novo PathState com índice incrementado (imutável). */
		PathState advance() {
			return index < path.length - 1 ? new PathState(path, index + 1) : this;
		}

		/** O NPC já chegou ao ponto corrente da rota BANV v2. */
		boolean chegou(Creature owner, float tolerance) {
			float[] c = current();
			return PositionUtil.getDistance(owner.getX(), owner.getY(), c[0], c[1]) <= Math.min(tolerance, 0.75f)
				&& Math.abs(owner.getZ() - c[2]) < 1.5f;
		}

		/** Retorna o waypoint corrente ou null se path vazio. */
		float[] current() {
			return (path != null && index < path.length) ? path[index] : null;
		}

		/** Verifica se há waypoints restantes acessíveis. */
		boolean hasNext() {
			return path != null && index < path.length;
		}
	}

	/** Referência atômica ao estado da rota — null representa "sem rota válida". */
	private final AtomicReference<PathState> pathRef = new AtomicReference<>(null);
	private long lastPathCalcTime;
	private volatile long unreachableSinceMs;
	private float lastTargetX;
	private float lastTargetY;
	private float lastTargetZ;

	private float lastSentDestX;
	private float lastSentDestY;
	private float lastSentDestZ;
	private byte lastSentHeading;
	private long lastMovePacketTime;

	public NpcMoveController(Npc owner) {
		super(owner);
	}

	private enum Destination {
		TARGET_OBJECT,
		POINT,
		FORCED_POINT
	}

	/**
	 * Move to current target
	 */
	public void moveToTargetObject() {
		boolean startedMoving = started.compareAndSet(false, true);
		if (startedMoving || destination != Destination.TARGET_OBJECT) {
			if (owner.getAi().isLogging()) {
				AILogger.moveinfo(owner, "MC: moveToTarget started");
			}
			destination = Destination.TARGET_OBJECT;
			clearCachedPath();
			updateLastMove();
			if (startedMoving) {
				owner.getController().onStartMove();
			}
		}
	}

	public boolean moveToPoint(float x, float y, float z) {
		boolean startedMoving = started.compareAndSet(false, true);
		if (owner.getAi().isLogging()) {
			AILogger.moveinfo(owner, "MC: moveToPoint (startedMoving=" + startedMoving + ")");
		}
		destination = Destination.POINT;
		clearCachedPath();
		cancelFollow();
		pointX = x;
		pointY = y;
		pointZ = z;
		updateLastMove();
		if (startedMoving)
			owner.getController().onStartMove();
		return true;
	}

	public void forcedMoveToPoint(float x, float y, float z) {
		if (started.compareAndSet(false, true)) {
			if (owner.getAi().isLogging()) {
				AILogger.moveinfo(owner, "MC: forcedMoveToPoint started");
			}
			destination = Destination.FORCED_POINT;
			clearCachedPath();
			cancelFollow();
			pointX = x;
			pointY = y;
			pointZ = z;
			updateLastMove();
			owner.getController().onStartMove();
		}
	}

	public void moveToNextPoint() {
		if (started.compareAndSet(false, true)) {
			if (owner.getAi().isLogging()) {
				AILogger.moveinfo(owner, "MC: moveToNextPoint started");
			}
			destination = Destination.POINT;
			clearCachedPath();
			cancelFollow();
			updateLastMove();
			owner.getController().onStartMove();
		}
	}

	@Override
	public void moveToDestination() {
		if (owner.getAi().isLogging()) {
			AILogger.moveinfo(owner, "moveToDestination destination: " + destination);
		}
		if (owner.isDead()) {
			abortMove();
			return;
		}
		if (!owner.canPerformMove()) {
			if (owner.getAi().isLogging()) {
				AILogger.moveinfo(owner, "moveToDestination can't perform move");
			}
			if (started.compareAndSet(true, false)) {
				cancelFollow();
				clearCachedPath();
				setAndSendStopMove(owner);
				updateLastMove();
			}
			return;
		}
		if (started.compareAndSet(false, true)) {
			updateLastMove();
			setAndSendStartMove(owner);
		}

		switch (destination) {
			case TARGET_OBJECT:
				VisibleObject target = owner.getTarget();
				if (target == null || !(target instanceof Creature)) {
					cancelFollow();
					clearCachedPath();
					return;
				}

				Creature creature = (Creature) target;
				float targetX = creature.getX();
				float targetY = creature.getY();
				float targetZ = creature.getZ();

				// ========================================================
				// CAMADA PRIMÁRIA: BANV v2 Navigation (GeoService + PathSearch / FlightRoute)
				// ========================================================
				cancelFollow();
				if (GeoDataConfig.NAVIGATION_ENABLE) {
					long now = System.currentTimeMillis();
					PathState ps = pathRef.get();
					boolean hasNav = GeoService.getInstance().getNavigation(owner.getWorldId()) != null;

					boolean needRepath = (ps == null || !ps.hasNext());
					if (!needRepath && ps.path != null && ps.path.length > 0) {
						float distFromTargetAtCalc = (float) PositionUtil.getDistance(targetX, targetY, targetZ, lastTargetX, lastTargetY, lastTargetZ);
						if (distFromTargetAtCalc > 1.5f && (now - lastPathCalcTime) >= 400) {
							needRepath = true;
						} else if ((now - lastPathCalcTime) >= 1200) {
							needRepath = true;
						}
					}

					if (needRepath) {
						lastPathCalcTime = now;
						float[][] newPath = GeoService.getInstance().findNavigationRoute(owner, targetX, targetY, targetZ);
						if (newPath != null && newPath.length > 0) {
							unreachableSinceMs = 0L;
							lastTargetX = targetX;
							lastTargetY = targetY;
							lastTargetZ = targetZ;

							int startIdx = 0;
							if (newPath.length > 1 && PositionUtil.isInRange(owner, newPath[0][0], newPath[0][1], newPath[0][2], 0.75f)) {
								startIdx = 1;
							}
							ps = new PathState(newPath, startIdx);
							pathRef.set(ps);
						} else {
							if (ps != null && ps.hasNext()) {
								lastPathCalcTime = now + 400;
							} else {
								if (!hasNav && canWalkDirectly(owner, targetX, targetY, targetZ)) {
									unreachableSinceMs = 0L;
									moveToLocation(targetX, targetY, targetZ);
									break;
								}
								if (hasNav && unreachableSinceMs == 0L) {
									unreachableSinceMs = now;
								}
								lastPathCalcTime = now + 300;
								break;
							}
						}
					}

					if (ps != null && ps.hasNext()) {
						float speed = owner.getGameStats().getMovementSpeedFloat();
						float tolerance = Math.max(0.75f, speed * 0.25f);

						while (ps.hasNext()
								&& ps.index < ps.path.length - 1
								&& ps.chegou(owner, tolerance)) {
							ps = ps.advance();
							pathRef.set(ps);
						}

						float[] nextPoint = ps.current();
						if (nextPoint != null) {
							moveToLocation(nextPoint[0], nextPoint[1], nextPoint[2]);
							break;
						}
					}
				} else if (canWalkDirectly(owner, targetX, targetY, targetZ)) {
					moveToLocation(targetX, targetY, targetZ);
				}
				break;

		case POINT:
			case FORCED_POINT:
				cancelFollow();
				if (owner.getAi().getState() == AIState.RETURNING) {
					double dist2DToPoint = PositionUtil.getDistance(owner.getX(), owner.getY(), pointX, pointY);
					if (dist2DToPoint <= 0.6f && Math.abs(owner.getZ() - pointZ) <= 3.0f) {
						TargetEventHandler.onTargetReached((NpcAI) owner.getAi());
						break;
					}
				}
				// Rota fixa (npc_walker): anda em linha reta de um passo ao outro, ancorando altura ao chão
				if (destination == Destination.POINT && owner.isPathWalker()
					&& (owner.getAi().getState() == AIState.WALKING || owner.getAi().getState() == AIState.FORCED_WALKING)) {
					moveToLocation(pointX, pointY, pointZ);
					break;
				}
				if (GeoDataConfig.NAVIGATION_ENABLE && destination == Destination.POINT) {
					PathState ps = pathRef.get();
					boolean hasNav = GeoService.getInstance().getNavigation(owner.getWorldId()) != null;
					if (ps == null || !ps.hasNext()) {
						float[][] newPath = GeoService.getInstance().findNavigationRoute(owner, pointX, pointY, pointZ);
						int startIdx = 0;
						if (newPath != null && newPath.length > 1
							&& PositionUtil.isInRange(owner, newPath[0][0], newPath[0][1], newPath[0][2], 0.75f)) {
							startIdx = 1;
						}
						ps = (newPath != null && newPath.length > 0) ? new PathState(newPath, startIdx) : null;
						pathRef.set(ps);
						if (ps == null) {
							if (!hasNav && canWalkDirectly(owner, pointX, pointY, pointZ)) {
								moveToLocation(pointX, pointY, pointZ);
							} else if (owner.getAi().getState() == AIState.RETURNING) {
								recoverReturningMovement();
							} else {
								abortMove();
							}
							break;
						}
					}
					if (ps != null && ps.hasNext()) {
						float speed = owner.getGameStats().getMovementSpeedFloat();
						float tolerance = Math.max(0.75f, speed * 0.25f);

						while (ps.index < ps.path.length - 1
								&& ps.chegou(owner, tolerance)) {
							ps = ps.advance();
							pathRef.set(ps);
						}
						float[] nextPoint = ps.current();
						if (nextPoint != null) {
							moveToLocation(nextPoint[0], nextPoint[1], nextPoint[2]);
							break;
						}
					}
				}

				if (destination == Destination.FORCED_POINT || canWalkDirectly(owner, pointX, pointY, pointZ)) {
					moveToLocation(pointX, pointY, pointZ);
				} else if (owner.getAi().getState() == AIState.RETURNING) {
					recoverReturningMovement();
				} else {
					abortMove();
				}
				break;
		}
		updateLastMove();
	}

	private synchronized void recoverReturningMovement() {
		while (lastSteps != null && !lastSteps.isEmpty()) {
			Point3D step = lastSteps.removeLast();
			if (step != null && !PositionUtil.isInRange(owner, step.getX(), step.getY(), step.getZ(), 1.5f)) {
				pointX = step.getX();
				pointY = step.getY();
				pointZ = step.getZ();
				clearCachedPath();
				moveToLocation(pointX, pointY, pointZ);
				return;
			}
		}
		SpawnTemplate spawn = owner.getSpawn();
		if (spawn != null) {
			float spawnX = spawn.getX();
			float spawnY = spawn.getY();
			float spawnZ = com.aionemu.gameserver.spawnengine.SpawnEngine.resolveSpawnGroundZ(
					owner.getWorldId(), spawnX, spawnY, spawn.getZ(), owner.getInstanceId());
			World.getInstance().updatePosition(owner, spawnX, spawnY, spawnZ, spawn.getHeading(), true);
			PacketSendUtility.broadcastPacket(owner, new SM_MOVE(owner));
		}
		TargetEventHandler.onTargetReached((NpcAI) owner.getAi());
	}

	private boolean isOnGround(Creature creature) {
		return !creature.isFlying() && !creature.getMoveController().isJumping() && (creature.getMoveController().getMovementMask() & MovementMask.FALL) == 0;
	}

	/**
	 * Sets pointX, pointY and pointZ to valid geo coordinates near or at given position. Tries to detect and stop at cliffs or steep hills.
	 *
	 * @return True if new geo point was set, false if old one was kept (either because it's still valid or needs to be rechecked at the next interval).
	 */
	private boolean trySetValidGeoPoint(float targetX, float targetY) {
		if (pointX == 0 && pointY == 0 && pointZ == 0) {
			pointX = owner.getX();
			pointY = owner.getY();
			pointZ = owner.getZ();
			owner.getGameStats().setNextGeoZUpdate(0);
		}
		long nowMillis = System.currentTimeMillis();
		if (nowMillis < owner.getGameStats().getNextGeoZUpdate())
			return false;
		float distance2D = (float) PositionUtil.getDistance(pointX, pointY, targetX, targetY);
		if (distance2D < MOVE_CHECK_OFFSET)
			return false; // no need to recalculate
		if (distance2D > MAX_GEO_POINT_DISTANCE) {
			double angleRadians = Math.toRadians(PositionUtil.calculateAngleFrom(pointX, pointY, targetX, targetY));
			targetX = pointX + (float) (Math.cos(angleRadians) * MAX_GEO_POINT_DISTANCE);
			targetY = pointY + (float) (Math.sin(angleRadians) * MAX_GEO_POINT_DISTANCE);
			distance2D = MAX_GEO_POINT_DISTANCE;
		}
		float maxZDiff = distance2D + MOVE_CHECK_OFFSET;
		float geoZ = Float.NaN;
		if (GeoDataConfig.NAVIGATION_ENABLE) {
			geoZ = GeoService.getInstance().getNavigationSurfaceZ(owner.getWorldId(), targetX, targetY, pointZ);
		}
		if (Float.isNaN(geoZ) && GeoDataConfig.GEO_ENABLE) {
			geoZ = GeoService.getInstance().getZ(owner.getWorldId(), targetX, targetY, pointZ + maxZDiff, pointZ - maxZDiff, owner.getInstanceId());
		}
		if (Float.isNaN(geoZ)) {
			owner.getGameStats().setNextGeoZUpdate(nowMillis + 1000);
			return false;
		}
		pointX = targetX;
		pointY = targetY;
		pointZ = geoZ;
		owner.getGameStats().setNextGeoZUpdate(nowMillis + 500);
		return true;
	}

	private void moveToLocation(float targetX, float targetY, float targetZ) {
		float ownerX = owner.getX();
		float ownerY = owner.getY();
		float ownerZ = owner.getZ();

		if (owner.getAi().isLogging()) {
			AILogger.moveinfo(owner, "OLD targetDestX: " + targetDestX + " targetDestY: " + targetDestY + " targetDestZ " + targetDestZ);
		}

		// to prevent broken walkers in case of activating/deactivating zones
		if (targetX == 0 && targetY == 0) {
			targetX = owner.getSpawn().getX();
			targetY = owner.getSpawn().getY();
			targetZ = owner.getSpawn().getZ();
			clearBackSteps();
		} else if (owner.getAi().getState() == AIState.FIGHT || owner.getAi().getState() == AIState.FOLLOWING
				|| owner.getAi().getState() == AIState.FEAR) {
			tryStoreStep(ownerX, ownerY, ownerZ);
		}

		boolean verticalRoute = isVerticalRoute();
		if (!owner.isFlying() && GeoDataConfig.GEO_ENABLE && !verticalRoute) {
			boolean needResolve = targetX != pisoOrigemX || targetY != pisoOrigemY || targetZ != pisoOrigemZ
				|| (Float.isNaN(pisoAnchorOwnerZ) || (Math.abs(ownerZ - pisoAnchorOwnerZ) > 2.0f && Math.abs(pisoZ - targetZ) > 0.5f));
			if (needResolve) {
				pisoOrigemX = targetX;
				pisoOrigemY = targetY;
				pisoOrigemZ = targetZ;
				pisoAnchorOwnerZ = ownerZ;
				pisoZ = resolveGroundTargetZ(ownerX, ownerY, ownerZ, targetX, targetY, targetZ);
			}
			targetZ = pisoZ;
		}

		boolean destinationChanged = targetX != targetDestX || targetY != targetDestY || targetZ != targetDestZ;
		if (targetX != targetDestX || targetY != targetDestY)
			heading = PositionUtil.getHeadingTowards(ownerX, ownerY, targetX, targetY);

		targetDestX = targetX;
		targetDestY = targetY;
		targetDestZ = targetZ;

		if (owner.getAi().isLogging()) {
			AILogger.moveinfo(owner, "ownerX=" + ownerX + " ownerY=" + ownerY + " ownerZ=" + ownerZ);
			AILogger.moveinfo(owner, "targetDestX: " + targetDestX + " targetDestY: " + targetDestY + " targetDestZ " + targetDestZ);
		}

		float currentSpeed = owner.getGameStats().getMovementSpeedFloat();
		float futureDistPassed = currentSpeed * (System.currentTimeMillis() - lastMoveUpdate) / 1000f;
		float dist = (float) PositionUtil.getDistance(ownerX, ownerY, ownerZ, targetX, targetY, targetZ);
		float dist2D = (float) PositionUtil.getDistance(ownerX, ownerY, targetX, targetY);

		if (owner.getAi().isLogging()) {
			AILogger.moveinfo(owner, "futureDist: " + futureDistPassed + " dist: " + dist);
		}

		if (dist == 0 || (owner.getAi().getState() == AIState.RETURNING && dist2D <= 0.35f && Math.abs(ownerZ - targetZ) <= 2.5f
				&& (pathRef.get() == null || !pathRef.get().hasNext()))) {
			if (owner.getAi().getState() == AIState.RETURNING) {
				if (owner.getAi().isLogging()) {
					AILogger.moveinfo(owner, "State RETURNING: abort move");
				}
				TargetEventHandler.onTargetReached((NpcAI) owner.getAi());
			}
			return;
		}

		if (futureDistPassed > dist) {
			futureDistPassed = dist;
		}

		if (futureDistPassed == dist && GeoDataConfig.NAVIGATION_ENABLE
				&& (destination == Destination.TARGET_OBJECT || destination == Destination.POINT)) {
			// Avança índice ao chegar no waypoint atual (operação atômica CAS)
			PathState ps = pathRef.get();
			if (ps != null) {
				if (ps.index < ps.path.length - 1) {
					pathRef.compareAndSet(ps, ps.advance());
				} else {
					pathRef.set(null); // Rota concluída
				}
			}
		}

		float distFraction = futureDistPassed / dist;
		float newX = (targetDestX - ownerX) * distFraction + ownerX;
		float newY = (targetDestY - ownerY) * distFraction + ownerY;
		float newZ = (targetDestZ - ownerZ) * distFraction + ownerZ;

		// Clamping de Z contínuo a cada tick para impedir flutuação ou afundamento sob o relevo/pontes.
		if (verticalRoute) {
			// em rota vertical (elevador) o z segue a reta até o ponto
		} else if (!owner.isFlying()) {
			float surfaceZ = Float.NaN;
			if (GeoDataConfig.GEO_ENABLE)
				surfaceZ = GeoService.getInstance().getZ(owner.getWorldId(), newX, newY, Math.max(ownerZ, newZ) + 0.6f, Math.min(ownerZ, newZ) - 2.0f,
					owner.getInstanceId());
			if (Float.isNaN(surfaceZ) && GeoDataConfig.NAVIGATION_ENABLE)
				surfaceZ = GeoService.getInstance().getNavigationSurfaceZ(owner.getWorldId(), newX, newY, newZ);
			if (Float.isNaN(surfaceZ) && GeoDataConfig.GEO_ENABLE) {
				// Busca de fallback limitada a +1.6m acima (nunca puxa NPC terrestre para tetos/pilares/pontes acima)
				float highZ = Math.max(ownerZ, newZ) + 1.6f;
				float lowZ = Math.min(ownerZ, newZ) - 10.0f;
				surfaceZ = GeoService.getInstance().getZ(owner.getWorldId(), newX, newY, highZ, lowZ, owner.getInstanceId());
			}
			if (!Float.isNaN(surfaceZ)) {
				newZ = surfaceZ;
			}
		} else if (owner.getAi().getState() == AIState.RETURNING) {
			float surfaceZ = Float.NaN;
			if (GeoDataConfig.NAVIGATION_ENABLE) {
				surfaceZ = GeoService.getInstance().getNavigationSurfaceZ(owner.getWorldId(), newX, newY, newZ);
			}
			if (Float.isNaN(surfaceZ) && GeoDataConfig.GEO_ENABLE) {
				float highZ = Math.max(ownerZ, newZ) + 15.0f;
				float lowZ = Math.min(ownerZ, newZ) - 25.0f;
				surfaceZ = GeoService.getInstance().getZ(owner.getWorldId(), newX, newY, highZ, lowZ, owner.getInstanceId());
			}
			if (!Float.isNaN(surfaceZ)) {
				newZ = surfaceZ;
			}
		}
		if (owner.getAi().isLogging()) {
			AILogger.moveinfo(owner, "newX=" + newX + " newY=" + newY + " newZ=" + newZ + " mask=" + movementMask);
		}

		World.getInstance().updatePosition(owner, newX, newY, newZ, heading, false);

		byte newMask = getMoveMask();
		long now = System.currentTimeMillis();

		float destDeltaSq = (targetX - lastSentDestX) * (targetX - lastSentDestX) + (targetY - lastSentDestY) * (targetY - lastSentDestY);
		int headingDiff = Math.abs(heading - lastSentHeading);
		if (headingDiff > 128) {
			headingDiff = 256 - headingDiff;
		}

		boolean sendPacket = false;
		if (movementMask != newMask) {
			sendPacket = true;
			movementMask = newMask;
		} else if (lastSentDestX == 0 && lastSentDestY == 0) {
			sendPacket = true;
		} else if (destination != Destination.TARGET_OBJECT) {
			// Andando até um ponto (rota, andar aleatório, retorno): como o oficial, um SM_MOVE por destino e o cliente anda sozinho
			// até ele (o SM_NPC_INFO também leva destino e mask para quem chega depois). O reenvio periódico da posição fazia o
			// cliente reposicionar o NPC a cada ~1 s: trancos que pareciam aceleração.
			sendPacket = targetX != lastSentDestX || targetY != lastSentDestY || targetZ != lastSentDestZ;
		} else if (destDeltaSq > 1.44f) { // Destino alterou mais de 1.2 metros (fuga do alvo)
			sendPacket = true;
		} else if (headingDiff > 20) { // Mudança de direção significativa (> ~28 graus)
			sendPacket = true;
		} else if ((now - lastMovePacketTime) >= 800) { // Heartbeat de sincronia ao perseguir um alvo que se move
			sendPacket = true;
		}

		if (sendPacket) {
			lastSentDestX = targetX;
			lastSentDestY = targetY;
			lastSentDestZ = targetZ;
			lastSentHeading = heading;
			lastMovePacketTime = now;
			PacketSendUtility.broadcastPacket(owner, new SM_MOVE(owner));
		}
	}

	private byte getMoveMask() {
		if (owner.getAi().getState() == AIState.RETURNING)
			return MovementMask.NPC_RUN_FAST;
		else if (owner.getAi().getState() == AIState.FOLLOWING)
			return MovementMask.NPC_WALK_SLOW;

		byte mask = MovementMask.IMMEDIATE;
		final Stat2 stat = owner.getGameStats().getMovementSpeed();
		if (owner.isInState(CreatureState.WEAPON_EQUIPPED) || owner.getAi().getState() == AIState.FIGHT) {
			mask = stat.getBonus() < 0 ? MovementMask.NPC_RUN_FAST : MovementMask.NPC_RUN_SLOW;
		} else if (owner.isInState(CreatureState.WALK_MODE) || owner.isInState(CreatureState.ACTIVE)) {
			mask = stat.getBonus() < 0 ? MovementMask.NPC_WALK_FAST : MovementMask.NPC_WALK_SLOW;
		} else {
			mask = MovementMask.NPC_RUN_FAST;
		}
		if (owner.isFlying())
			mask |= MovementMask.GLIDE;
		return mask;
	}

	@Override
	public void abortMove() {
		if (!started.get())
			return;
		resetMove();
		setAndSendStopMove(owner);
	}

	/**
	 * Initialize values to default ones
	 */
	public void resetMove() {
		if (owner.getAi().isLogging()) {
			AILogger.moveinfo(owner, "MC perform stop");
		}
		clearCachedPath();
		cancelFollow();
		owner.getController().onStopMove();
		started.set(false);
		targetDestX = 0;
		targetDestY = 0;
		targetDestZ = 0;
		pointX = 0;
		pointY = 0;
		pointZ = 0;
		nextPointFromGeo = false;
		lastSentDestX = 0;
		lastSentDestY = 0;
		lastSentDestZ = 0;
		lastSentHeading = 0;
		lastMovePacketTime = 0;
	}

	public WalkerTemplate getWalkerTemplate() {
		return walkerTemplate;
	}

	public void setWalkerTemplate(WalkerTemplate walkerTemplate, int stepIndex) {
		this.walkerTemplate = walkerTemplate;
		this.currentStep = walkerTemplate != null ? walkerTemplate.getRouteStep(stepIndex) : null;
	}

	public void setRouteStep(RouteStep step) {
		Point2D dest = null;
		if (owner.getWalkerGroup() != null && owner.getWalkerGroup().getWalkType() == WalkerGroupType.OFFSET) {
			// como no oficial: o membro vai ao seu ponto do passo (rota própria ou passo + deslocamento); o grupo sincroniza por índice
			List<RouteStep> passos = walkerTemplate.getRouteSteps();
			RouteStep seguinte = step.isLastStep() ? passos.get(0) : passos.get(step.getStepIndex() + 1);
			float[] alvo = owner.getWalkerGroup().getOffsetTarget(owner, step, seguinte);
			dest = new Point2D(alvo[0], alvo[1]);
			this.pointZ = alvo[2];
			owner.getWalkerGroup().setStep(owner, step.getStepIndex());
		} else if (owner.getWalkerGroup() != null) {
			dest = WalkerGroup.getLinePoint(new Point2D(currentStep.getX(), currentStep.getY()), new Point2D(step.getX(), step.getY()),
				owner.getWalkerGroup().getClusterData(owner));
			this.pointZ = currentStep.getZ();
			owner.getWalkerGroup().setStep(owner, step.getStepIndex());
		} else {
			this.pointZ = step.getZ();
			this.isStop = walkerTemplate.getLoopType() == LoopType.NONE && step.isLastStep();
		}
		this.currentStep = step;
		this.pointX = dest == null ? step.getX() : dest.getX();
		this.pointY = dest == null ? step.getY() : dest.getY();
		this.destination = Destination.POINT;
	}

	public RouteStep getCurrentStep() {
		return currentStep;
	}

	public boolean isVerticalRoute() {
		if (walkerTemplate == null || walkerTemplate.getRouteSteps() == null || walkerTemplate.getRouteSteps().size() < 2)
			return false;
		List<RouteStep> steps = walkerTemplate.getRouteSteps();
		float minX = Float.MAX_VALUE, maxX = -Float.MAX_VALUE;
		float minY = Float.MAX_VALUE, maxY = -Float.MAX_VALUE;
		float minZ = Float.MAX_VALUE, maxZ = -Float.MAX_VALUE;
		for (RouteStep s : steps) {
			if (s.getX() < minX) minX = s.getX();
			if (s.getX() > maxX) maxX = s.getX();
			if (s.getY() < minY) minY = s.getY();
			if (s.getY() > maxY) maxY = s.getY();
			if (s.getZ() < minZ) minZ = s.getZ();
			if (s.getZ() > maxZ) maxZ = s.getZ();
		}
		float horizSpan = Math.max(maxX - minX, maxY - minY);
		return horizSpan < 2.5f && (maxZ - minZ) > 4.0f;
	}

	/**
	 * Resolves a safe walkable floor Z at (targetX, targetY) anchored to the NPC's current elevation,
	 * preventing ground walkers from floating on elevated waypoints or snapping upward onto roofs/pillars.
	 */
	private float resolveGroundTargetZ(float ownerX, float ownerY, float ownerZ, float targetX, float targetY, float targetZ) {
		int worldId = owner.getWorldId();
		int instId = owner.getInstanceId();
		float dist2D = (float) PositionUtil.getDistance(ownerX, ownerY, targetX, targetY);
		float maxClimb = Math.min(10.0f, Math.max(1.8f, dist2D * 0.85f));
		float refZ = (targetZ > ownerZ + maxClimb) ? ownerZ : targetZ;

		// 1. Tight floor search near reference elevation (avoids overhead cornices/roofs)
		float piso = GeoService.getInstance().getZ(worldId, targetX, targetY, refZ + 1.0f, refZ - 2.5f, instId);
		if (!Float.isNaN(piso))
			return piso;

		// 2. Downward floor recovery (handles waypoints stored +2m..+15m above terrain/plaza)
		float cappedHigh = Math.min(targetZ, ownerZ + maxClimb) + 1.0f;
		float deepLow = Math.min(ownerZ, targetZ) - 15.0f;
		if (cappedHigh > deepLow) {
			piso = GeoService.getInstance().getZ(worldId, targetX, targetY, cappedHigh, deepLow, instId);
			if (!Float.isNaN(piso))
				return piso;
		}

		// 3. BANV v2 navigation graph fallback anchored at owner elevation
		if (GeoDataConfig.NAVIGATION_ENABLE) {
			piso = GeoService.getInstance().getNavigationSurfaceZ(worldId, targetX, targetY, refZ);
			if (!Float.isNaN(piso) && piso <= ownerZ + maxClimb + 1.0f)
				return piso;
		}
		return targetZ;
	}

	public boolean isReachedPoint() {
		if (owner.isFlying() || isVerticalRoute())
			return PositionUtil.isInRange(owner, pointX, pointY, pointZ, MOVE_OFFSET);
		// No chão o z do NPC é sempre o da superfície (navmesh/geo) e o destino efetivo resolvido fica em targetDestZ.
		// Chegou = x/y do passo, no mesmo andar (usando targetDestZ quando o passo foi ancorado ao piso real).
		float expectedZ = (targetDestX == pointX && targetDestY == pointY && targetDestZ != 0) ? targetDestZ : pointZ;
		return PositionUtil.getDistance(owner.getX(), owner.getY(), pointX, pointY) < MOVE_OFFSET
			&& Math.abs(owner.getZ() - expectedZ) < ARRIVAL_MAX_Z_DIFF;
	}

	public boolean isNextRouteStepChosen() {
		if (isStop) {
			WalkManager.stopWalking((NpcAI) owner.getAi());
			return false;
		}
		if (walkerTemplate == null) {
			WalkManager.stopWalking((NpcAI) owner.getAi());
			if (owner.getSpawn().getWalkerId() == null)
				return false;
			if (WalkerFormator.processClusteredNpc(owner, owner.getWorldId(), owner.getInstanceId()))
				return false;

			WalkerTemplate template = DataManager.WALKER_DATA.getWalkerTemplate(owner.getSpawn().getWalkerId());
			if (template == null) {
				WalkManager.fallbackToRandomWalk(owner, owner.getSpawn().getWalkerId());
				WalkManager.startWalking((NpcAI) owner.getAi());
				return false;
			}
			setWalkerTemplate(template, 0);
		}
		List<RouteStep> routeSteps = walkerTemplate.getRouteSteps();
		RouteStep nextStep = currentStep.isLastStep() ? routeSteps.get(0) : routeSteps.get(currentStep.getStepIndex() + 1);
		setRouteStep(nextStep);
		return true;
	}

	public boolean isChangingDirection() {
		return currentStep != null && currentStep.getStepIndex() == 0;
	}

	@Override
	public final float getTargetX2() {
		return started.get() ? targetDestX : owner.getX();
	}

	@Override
	public final float getTargetY2() {
		return started.get() ? targetDestY : owner.getY();
	}

	@Override
	public final float getTargetZ2() {
		return started.get() ? targetDestZ : owner.getZ();
	}

	public boolean isStop() {
		return isStop;
	}

	private synchronized void tryStoreStep(float x, float y, float z) {
		if (lastSteps == null)
			lastSteps = new LinkedList<>();
		Point3D lastStep = lastSteps.isEmpty() ? null : lastSteps.getLast();
		if (lastStep == null || !PositionUtil.isInRange(lastStep.getX(), lastStep.getY(), lastStep.getZ(), x, y, z, 10)) {
			if (owner.getAi().isLogging()) {
				AILogger.moveinfo(owner, "store back step: X=" + owner.getX() + " Y=" + owner.getY() + " Z=" + owner.getZ());
			}
			lastSteps.add(new Point3D(x, y, z));
			if (lastSteps.size() > 10)
				lastSteps.removeFirst();
		}
	}

	public synchronized void returnToLastStepOrSpawn() {
		cancelFollow();
		SpawnTemplate spawn = owner.getSpawn();
		float spawnX = spawn.getX();
		float spawnY = spawn.getY();
		float spawnZ = spawn.getZ();
		if (!owner.isFlying() && !spawn.isAerialSpawn()) {
			float resolvedZ = com.aionemu.gameserver.spawnengine.SpawnEngine.resolveSpawnGroundZ(
					owner.getWorldId(), spawnX, spawnY, spawnZ, owner.getInstanceId());
			if (!Float.isNaN(resolvedZ)) {
				spawnZ = resolvedZ;
			}
		}

		// CAMADA PRIMÁRIA: BANV v2 Navigation (Obedece o grafo de navegação até o ponto de spawn)
		if (GeoDataConfig.NAVIGATION_ENABLE) {
			clearCachedPath();
			float[][] newPath = GeoService.getInstance().findNavigationRoute(owner, spawnX, spawnY, spawnZ);
			if (newPath != null && newPath.length > 0) {
				boolean startedMoving = started.compareAndSet(false, true);
				int startIdx = (newPath.length > 1 && PositionUtil.isInRange(owner, newPath[0][0], newPath[0][1], newPath[0][2], 0.75f)) ? 1 : 0;
				pathRef.set(new PathState(newPath, startIdx));
				destination = Destination.POINT;
				pointX = spawnX;
				pointY = spawnY;
				pointZ = spawnZ;
				if (startedMoving) {
					owner.getController().onStartMove();
				}
				updateLastMove();
				return;
			}
		}

		// Retorno por passos anteriores registrados ou linha de visão direta via GeoService
		clearCachedPath();
		Point3D step = lastSteps == null || lastSteps.isEmpty() ? null : lastSteps.removeLast();
		while (step != null && !lastSteps.isEmpty() && PositionUtil.isInRange(owner, step.getX(), step.getY(), step.getZ(), 2)) {
			step = lastSteps.removeLast();
		}
		if (step == null || GeoService.getInstance().canSee(owner, spawnX, spawnY, spawnZ, IgnoreProperties.ANY_RACE)) {
			targetDestX = spawnX;
			targetDestY = spawnY;
			targetDestZ = spawnZ;
			if (owner.getAi().isLogging())
				AILogger.moveinfo(owner, "recall back step: spawn point");
		} else {
			targetDestX = step.getX();
			targetDestY = step.getY();
			targetDestZ = step.getZ();
			if (owner.getAi().isLogging())
				AILogger.moveinfo(owner, "recall back step: X=" + step.getX() + " Y=" + step.getY() + " Z=" + step.getZ());
		}
		moveToPoint(targetDestX, targetDestY, targetDestZ);
	}

	public synchronized void clearBackSteps() {
		lastSteps = null;
		movementMask = MovementMask.IMMEDIATE;
	}

	public void applyFollow(VisibleObject target) {
		fallbackToNormalMove(target);
	}

	public void cancelFollow() {
		// No-op: NavMesh controla movimento sem motores externos
	}

	public void fallbackToNormalMove(VisibleObject target) {
		if (target == null)
			return;
		if (!PositionUtil.isInRange(target, pointX, pointY, pointZ, MOVE_CHECK_OFFSET)) {
			if (GeoDataConfig.GEO_NPC_MOVE && !owner.isInFlyingState() && target instanceof Creature creature && (nextPointFromGeo || (nextPointFromGeo = !isOnGround(creature)))) {
				if (trySetValidGeoPoint(target.getX(), target.getY()) && nextPointFromGeo)
					nextPointFromGeo = !isOnGround(creature);
			} else {
				pointX = target.getX();
				pointY = target.getY();
				pointZ = target.getZ();
			}
		}
		moveToLocation(pointX, pointY, pointZ);
	}

	// Movimento direto em linha reta restrito a distâncias curtas (<= 4m, alcance melee)
	private static final float DIRECT_TARGET_MOVEMENT_MAX_DISTANCE = 4.0f;

	private float calculateMaxZDiff(float distanceXY, Creature target) {
		if (distanceXY < 1.0f) {
			return 1.2f;
		} else if (distanceXY < 3.0f) {
			return 2.0f;
		} else if (distanceXY < 5.0f) {
			return 3.0f;
		} else if (distanceXY < 8.0f) {
			return 5.0f;
		} else if (distanceXY < 10.0f) {
			return 7.0f;
		} else if (distanceXY < 15.0f) {
			return 10.0f;
		} else if (distanceXY < 20.0f) {
			return 15.0f;
		} else {
			return 20.0f;
		}
	}

	private boolean canUseDirectTargetMovement(Creature target, float targetX, float targetY, float targetZ) {
		if (target == null || !target.isSpawned() || target.isDead() || owner.isFlying() || target.isFlying())
			return false;
		double distance = PositionUtil.getDistance(owner.getX(), owner.getY(), owner.getZ(), targetX, targetY, targetZ);
		if (distance > DIRECT_TARGET_MOVEMENT_MAX_DISTANCE)
			return false;
		float maxZDiff = calculateMaxZDiff(
				(float) PositionUtil.getDistance(owner.getX(), owner.getY(), targetX, targetY), target);
		if (Math.abs(owner.getZ() - targetZ) > maxZDiff)
			return false;
		return !GeoDataConfig.GEO_ENABLE || GeoService.getInstance().canSee(owner, target);
	}

	private boolean isPathFailure(float[][] path) {
		return path == null || path.length == 0;
	}

	private boolean canWalkDirectly(Creature owner, float targetX, float targetY, float targetZ) {
		return !GeoDataConfig.GEO_ENABLE || GeoService.getInstance().canSee(owner, targetX, targetY, targetZ, IgnoreProperties.ANY_RACE);
	}

	/**
	 * Descarta a rota atual atomicamente.
	 * Seguro para ser chamado de qualquer thread: usa pathRef.set(null) que é atômico.
	 * Não há janela entre "ver path não-null" e "acessar path[index]" de outra thread.
	 */
	public void clearCachedPath() {
		pathRef.set(null);
		lastPathCalcTime = 0;
	}

	public long getMillisUnreachable() {
		long since = unreachableSinceMs;
		return since == 0L ? 0L : Math.max(0L, System.currentTimeMillis() - since);
	}

	public void resetUnreachable() {
		unreachableSinceMs = 0L;
	}
}
