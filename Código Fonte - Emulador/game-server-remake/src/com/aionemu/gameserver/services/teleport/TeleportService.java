package com.aionemu.gameserver.services.teleport;

import java.util.concurrent.FutureTask;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.lostacademy.nativepath.PathDatService;
import com.lostacademy.nav.NavData;
import com.lostacademy.nav.NavService;

import com.aionemu.gameserver.configs.administration.AdminConfig;
import com.aionemu.gameserver.configs.main.GeoDataConfig;
import com.aionemu.gameserver.configs.main.SecurityConfig;
import com.aionemu.gameserver.dao.PlayerBindPointDAO;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.dataholders.PlayerInitialData;
import com.aionemu.gameserver.model.CreatureType;
import com.aionemu.gameserver.model.EmotionType;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.TaskId;
import com.aionemu.gameserver.model.animations.ArrivalAnimation;
import com.aionemu.gameserver.model.animations.TeleportAnimation;
import com.aionemu.gameserver.model.gameobjects.Creature;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.Persistable.PersistentState;
import com.aionemu.gameserver.model.gameobjects.VisibleObject;
import com.aionemu.gameserver.model.gameobjects.player.BindPointPosition;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.player.RequestResponseHandler;
import com.aionemu.gameserver.model.gameobjects.state.CreatureState;
import com.aionemu.gameserver.model.items.storage.Storage;
import com.aionemu.gameserver.model.templates.flypath.FlyPathEntry;
import com.aionemu.gameserver.model.templates.npc.NpcTemplate;
import com.aionemu.gameserver.model.templates.portal.InstanceExit;
import com.aionemu.gameserver.model.templates.portal.PortalLoc;
import com.aionemu.gameserver.model.templates.portal.PortalPath;
import com.aionemu.gameserver.model.templates.portal.PortalScroll;
import com.aionemu.gameserver.model.templates.spawns.SpawnSearchResult;
import com.aionemu.gameserver.model.templates.spawns.SpawnSpotTemplate;
import com.aionemu.gameserver.model.templates.teleport.TelelocationTemplate;
import com.aionemu.gameserver.model.templates.teleport.TeleportLocation;
import com.aionemu.gameserver.model.templates.teleport.TeleportType;
import com.aionemu.gameserver.model.templates.teleport.TeleporterTemplate;
import com.aionemu.gameserver.network.aion.serverpackets.*;
import com.aionemu.gameserver.questEngine.model.QuestState;
import com.aionemu.gameserver.questEngine.model.QuestStatus;
import com.aionemu.gameserver.services.*;
import com.aionemu.gameserver.services.RecallService.CancelReason;
import com.aionemu.gameserver.services.instance.InstanceService;
import com.aionemu.gameserver.services.item.ItemPacketService.ItemUpdateType;
import com.aionemu.gameserver.services.player.PlayerReviveService;
import com.aionemu.gameserver.services.trade.PricesService;
import com.aionemu.gameserver.skillengine.model.Effect;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.utils.PositionUtil;
import com.aionemu.gameserver.utils.audit.AuditLogger;
import com.aionemu.gameserver.world.World;
import com.aionemu.gameserver.world.WorldMapInstance;
import com.aionemu.gameserver.world.WorldMapType;
import com.aionemu.gameserver.world.WorldPosition;
import com.aionemu.gameserver.world.geo.GeoService;

/**
 * @author Lost Academy Team & Durak
 */
public class TeleportService {

	private static final Logger log = LoggerFactory.getLogger(TeleportService.class);
	private static double[] eventPosAsmodians;
	private static double[] eventPosElyos;

	/**
	 * Official Classic 5.0 server-side minimum entry level per destination world.
	 * Enforced as a lower bound across teleporters, portals, hotspots, rifts, and return scrolls.
	 */
	public static int getWorldMinEntryLevel(int worldId) {
		return switch (worldId) {
			case 220040000 -> 20; // Beluslan (DF3)
			case 800040000 -> 60; // Tiamaranta Mesa (LDF4b)
			case 800060000 -> 65; // Teva (LDF4_Teva)
			case 330040000 -> 60; // Arena of Fate (IDEvent_damage_01)
			default -> 0;
		};
	}

	public static void teleportToFirstTeleportLocation(Player player, Npc teleporter, TeleportAnimation animation) {
		TeleporterTemplate teleporterTemplate = validateTeleporterAndGetTemplate(player, teleporter);
		if (teleporterTemplate == null)
			return;
		teleport(player, teleporterTemplate.getTeleLocIdData().getTelelocations().getFirst(), animation);
	}

	public static void teleport(Player player, TeleportLocation location, TeleportAnimation animation) {
		TelelocationTemplate locationTemplate = DataManager.TELELOCATION_DATA.getTelelocationTemplate(location.getLocId());
		if (locationTemplate == null) {
			log.warn("Missing teleloc_template in teleport_location.xml with locId {}", location.getLocId());
			PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_CANNOT_MOVE_TO_AIRPORT_NO_ROUTE());
			return;
		}

		// TODO: remove teleportation route if it's enemy fortress (1221, 1231, 1241)
		int id = SiegeService.getInstance().getSiegeIdByLocId(location.getLocId());
		if (id > 0 && !SiegeService.getInstance().getSiegeLocation(id).isCanTeleport(player)) {
			PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_CANNOT_MOVE_TO_AIRPORT_NO_ROUTE());
			return;
		}
		if (location.getRequiredQuest() != 0 && !player.isCompleteQuest(location.getRequiredQuest())) {
			PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_CANNOT_MOVE_TO_AIRPORT_NEED_FINISH_QUEST());
			return;
		}
		int requiredLevel = Math.max(location.getMinLevel(), getWorldMinEntryLevel(locationTemplate.getMapId()));
		if (requiredLevel > 0 && !AdminConfig.canBypassEntryRequirements(player) && player.getLevel() < requiredLevel) {
			PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_CANT_INSTANCE_ENTER_LEVEL());
			return;
		}

		if (!checkKinahForTransportation(location, player))
			return;

		if (location.getType().equals(TeleportType.FLIGHT)) {
			if (SecurityConfig.ENABLE_FLYPATH_VALIDATOR) {
				FlyPathEntry flypath = DataManager.FLY_PATH.getPathTemplate(location.getLocId());
				if (flypath == null) {
					AuditLogger.log(player, "tried to use invalid flyPath #" + location.getLocId());
					PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_CANNOT_MOVE_TO_AIRPORT_NO_ROUTE());
					return;
				}

				double dist = PositionUtil.getDistance(player, flypath.getStartX(), flypath.getStartY(), flypath.getStartZ());
				if (dist > 7) {
					AuditLogger.log(player, "tried to use flyPath #" + location.getLocId() + " but he's too far " + dist);
					PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_CANNOT_MOVE_TO_AIRPORT_NO_ROUTE());
					return;
				}

				if (player.getWorldId() != flypath.getStartWorldId()) {
					AuditLogger.log(player, "tried to use flyPath #" + location.getLocId() + " from invalid start world " + player.getWorldId()
						+ ", expected " + flypath.getStartWorldId());
					PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_CANNOT_MOVE_TO_AIRPORT_NO_ROUTE());
					return;
				}
				player.setCurrentFlypath(flypath);
			}
			abortPlayerActions(player);
			player.setState(CreatureState.FLYING);
			player.unsetState(CreatureState.ACTIVE);
			player.setFlightTeleportId(location.getTeleportId());
			PacketSendUtility.broadcastPacket(player, new SM_EMOTION(player, EmotionType.START_FLYTELEPORT, location.getTeleportId(), 0), true);
		} else {
			int instanceId = 1;
			int mapId = locationTemplate.getMapId();
			if (player.getWorldId() == mapId) {
				instanceId = player.getInstanceId();
			}
			sendLoc(player, mapId, instanceId, locationTemplate.getX(), locationTemplate.getY(), locationTemplate.getZ(),
				(byte) locationTemplate.getHeading(), animation);
		}
	}

	public static TeleporterTemplate validateTeleporterAndGetTemplate(Player player, Npc teleporter) {
		TeleporterTemplate template = DataManager.TELEPORTER_DATA.getTeleporterTemplateByNpcId(teleporter.getNpcId());
		if (template == null) {
			AuditLogger.log(player, "tried to use invalid teleporter " + teleporter + " (no teleporter data) at " + player.getPosition());
			PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_CANNOT_MOVE_TO_AIRPORT_WRONG_NPC());
			return null;
		}
		CreatureType creatureType = teleporter.getType(player);
		if (creatureType != CreatureType.FRIEND && creatureType != CreatureType.SUPPORT) {
			AuditLogger.log(player, "tried to use invalid teleporter " + teleporter + " (wrong race) at " + player.getPosition());
			PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_CANNOT_MOVE_TO_AIRPORT_WRONG_NPC());
			return null;
		}
		if (!PositionUtil.isInTalkRange(player, teleporter)) {
			PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_CANNOT_MOVE_TO_AIRPORT_FAR_FROM_NPC());
			return null;
		}
		if (player.isInFlyingState()) {
			PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_CANNOT_USE_AIRPORT_WHEN_FLYING());
			return null;
		}
		return template;
	}

	private static boolean checkKinahForTransportation(TeleportLocation location, Player player) {
		Storage inventory = player.getInventory();

		long transportationPrice;

		// If HiPassEffect is active, then all flight/teleport prices are 1 kinah
		if (player.getEffectController().hasAbnormalEffect(Effect::isHiPass))
			transportationPrice = 1;
		else {
			int basePrice = location.getPrice();
			// TODO check for location.getPricePvp()
			transportationPrice = PricesService.getPriceForService(basePrice, player.getRace());
		}

		if (!inventory.tryDecreaseKinah(transportationPrice, ItemUpdateType.DEC_KINAH_FLY)) {
			PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_NOT_ENOUGH_KINA(transportationPrice));
			return false;
		}
		return true;
	}

	private static void sendLoc(Player player, int worldId, int instanceId, float x, float y, float z, byte h, TeleportAnimation animation) {
		abortPlayerActions(player);
		com.lostacademy.Dps_Meter.DpsService.sendPlayerState(player, true, true);
		if (player.getWorldId() != worldId) {
			NavData.getInstance().onPlayerEnterMap(worldId);
		}
		// despawn from world and send animation to others (also ends flying)
		World.getInstance().despawn(player, animation.getDefaultObjectDeleteAnimation());

		SpawnTask spawnTask = new SpawnTask(player, worldId, instanceId, x, y, z, h, animation);
		if (animation == TeleportAnimation.NONE) // instant teleport (don't wait for player fade-out)
			spawnTask.run();
		else {
			// send teleport animation to player and trigger CM_TELEPORT_ANIMATION_DONE when the animation ended
			PacketSendUtility.sendPacket(player, new SM_TELEPORT_LOC(worldId, instanceId, x, y, z, h, animation));
			// task will be triggered from CM_TELEPORT_ANIMATION_DONE
			player.getController().addTask(TaskId.TELEPORT, new FutureTask<Void>(spawnTask, null));
		}
	}

	private static void abortPlayerActions(Player player) {
		if (player.hasStore())
			PrivateStoreService.closePrivateStore(player);
		RecallService.getInstance().cancel(player, CancelReason.CANCELLED);
		player.getController().cancelCurrentSkill(null);
		player.setTarget(null);
	}

	private static void spawnOnSameMap(Player player) {
		PacketSendUtility.sendPacket(player, new SM_CHANNEL_INFO(player.getPosition()));
		PacketSendUtility.sendPacket(player, new SM_PLAYER_INFO(player));
		PacketSendUtility.sendPacket(player, new SM_STATS_INFO(player));
		PacketSendUtility.sendPacket(player, new SM_MOTION(player.getObjectId(), player.getMotions().getActiveMotions()));
		World.getInstance().spawn(player);
		World.getInstance().spawn(player.getPet());
		player.getController().startProtectionActiveTask();
		player.getEffectController().updatePlayerEffectIcons(null);
		player.getController().updateZone();
		player.setPortAnimation(ArrivalAnimation.NONE);
		com.lostacademy.Dps_Meter.DpsService.sendPlayerState(player, true, false);
	}

	public static void teleportTo(Player player, WorldPosition pos) {
		if (player.getWorldId() == pos.getMapId()) {
			abortPlayerActions(player);
			World.getInstance().setPosition(player.getPet(), pos.getMapId(), pos.getInstanceId(), pos.getX(), pos.getY(), pos.getZ(), pos.getHeading());
			World.getInstance().setPosition(player, pos.getMapId(), pos.getInstanceId(), pos.getX(), pos.getY(), pos.getZ(), pos.getHeading());
			spawnOnSameMap(player);
		} else if (player.isDead()) {
			teleportDeadTo(player, pos.getMapId(), pos.getInstanceId(), pos.getX(), pos.getY(), pos.getZ(), pos.getHeading());
		} else {
			teleportTo(player, pos.getMapId(), pos.getInstanceId(), pos.getX(), pos.getY(), pos.getZ(), pos.getHeading(), TeleportAnimation.NONE);
		}
	}

	public static void teleportDeadTo(Player player, int worldId, int instanceId, float x, float y, float z, byte heading) {
		int currentWorldId = player.getWorldId();
		if (currentWorldId != worldId || player.getInstanceId() != instanceId) {
			InstanceService.onLeaveInstance(player);
			if (currentWorldId != worldId) {
				NavData.getInstance().onPlayerLeaveMap(currentWorldId);
				NavData.getInstance().onPlayerEnterMap(worldId);
			}
		}
		World.getInstance().setPosition(player, worldId, instanceId, x, y, z, heading);
		PacketSendUtility.sendPacket(player, new SM_CHANNEL_INFO(player.getPosition()));
		PacketSendUtility.sendPacket(player, new SM_PLAYER_SPAWN(player));
		player.setPortAnimation(ArrivalAnimation.LANDING);
		PacketSendUtility.sendPacket(player, new SM_PLAYER_INFO(player));

		if (player.isLegionMember() && player.getLegionMember().getWorldId() != worldId)
			LegionService.getInstance().updateMemberInfo(player);
	}

	public static void teleportTo(Player player, int worldId, float x, float y, float z) {
		teleportTo(player, worldId, x, y, z, player.getHeading(), TeleportAnimation.NONE);
	}

	public static void teleportTo(Player player, int worldId, float x, float y, float z, byte h) {
		teleportTo(player, worldId, x, y, z, h, TeleportAnimation.NONE);
	}

	public static void teleportTo(Player player, int worldId, float x, float y, float z, byte h, TeleportAnimation animation) {
		teleportTo(player, worldId, player.getWorldId() != worldId ? 1 : player.getInstanceId(), x, y, z, h, animation);
	}

	public static void teleportTo(Player player, int worldId, int instanceId, float x, float y, float z) {
		teleportTo(player, worldId, instanceId, x, y, z, player.getHeading(), TeleportAnimation.NONE);
	}

	public static void teleportTo(Player player, int worldId, int instanceId, float x, float y, float z, byte h) {
		teleportTo(player, worldId, instanceId, x, y, z, h, TeleportAnimation.NONE);
	}

	public static void teleportTo(Player player, WorldMapInstance instance, float x, float y, float z) {
		teleportTo(player, instance.getMapId(), instance.getInstanceId(), x, y, z, player.getHeading(), TeleportAnimation.NONE);
	}

	public static void teleportTo(Player player, WorldMapInstance instance, float x, float y, float z, byte h) {
		teleportTo(player, instance.getMapId(), instance.getInstanceId(), x, y, z, h, TeleportAnimation.NONE);
	}

	public static void teleportTo(Player player, WorldMapInstance instance, float x, float y, float z, byte h, TeleportAnimation animation) {
		teleportTo(player, instance.getMapId(), instance.getInstanceId(), x, y, z, h, animation);
	}

	public static void teleportTo(final Player player, final int worldId, final int instanceId, final float x, final float y, final float z,
		final byte heading, TeleportAnimation animation) {
		if (player.isDead()) {
			PlayerReviveService.revive(player, 20, 20, true, 0);
		} else if (DuelService.getInstance().isDueling(player)) {
			DuelService.getInstance().loseDuel(player);
		}
		sendLoc(player, worldId, instanceId, x, y, z, heading, animation);
	}

	public static void showMap(Player player, Npc npc) {
		TeleporterTemplate template = validateTeleporterAndGetTemplate(player, npc);
		if (template != null)
			PacketSendUtility.sendPacket(player, new SM_TELEPORT_MAP(npc.getObjectId(), template.getTeleportId()));
	}

	public static void teleportToPrison(Player player) {
		if (player.getRace() == Race.ELYOS)
			teleportTo(player, WorldMapType.LF_PRISON.getId(), 275, 239, 49);
		else if (player.getRace() == Race.ASMODIANS)
			teleportTo(player, WorldMapType.DF_PRISON.getId(), 275, 239, 49);
	}

	/** Raio máximo permitido para resolução de destino de teleporte de quest próximo ao NPC (Seção 10). */
	public static final float MAX_QUEST_TELEPORT_RADIUS = 3.0f;
	private static final float MAX_QUEST_TELEPORT_Z_DELTA = 1.5f;
	private static final float MAX_QUEST_TELEPORT_SLOPE = 0.75f; // ~37 graus (rejeita penhascos e muros íngremes)
	private static final float BODY_CLEARANCE_RADIUS = 0.45f;
	private static final float[] QUEST_TELEPORT_ANGLE_OFFSETS_DEG = { 0f, 30f, -30f, 60f, -60f, 90f, -90f, 120f, -120f, 150f, -150f, 180f };

	/**
	 * Posição resolvida e orientada voltada para o NPC de destino.
	 */
	public record SafeTeleportSpot(float x, float y, float z, byte heading) {
	}

	/**
	 * Calcula o heading do Aion (0..119, 3 graus por unidade) a partir de (fromX, fromY) olhando diretamente para (toX, toY).
	 */
	public static byte computeHeadingTowards(float fromX, float fromY, float toX, float toY) {
		double dx = toX - fromX;
		double dy = toY - fromY;
		if (Math.abs(dx) < 1e-4 && Math.abs(dy) < 1e-4) {
			return 0;
		}
		double deg = Math.toDegrees(Math.atan2(dy, dx));
		if (deg < 0.0) {
			deg += 360.0;
		}
		int h = (int) Math.round(deg / 3.0) % 120;
		if (h < 0) {
			h += 120;
		}
		return (byte) h;
	}

	/**
	 * Resolve uma posição segura, caminhável e livre de colisão dentro de no máximo {@link #MAX_QUEST_TELEPORT_RADIUS} (3.0m)
	 * ao redor do NPC de destino, utilizando GeoData, PathDat e NavMesh já existentes, e sempre orienta o personagem para o NPC.
	 */
	public static SafeTeleportSpot resolveSafeNpcTeleportPosition(int worldId, int instanceId, float npcX, float npcY, float npcZ, byte npcHeading,
		float npcRadius) {
		GeoService geo = GeoService.getInstance();
		PathDatService pathDat = PathDatService.getInstance();
		NavService nav = NavService.getInstance();

		float baseNpcZ = npcZ;
		boolean hasGeo = GeoDataConfig.GEO_ENABLE;
		if (hasGeo) {
			float geoNpcZ = geo.getZ(worldId, npcX, npcY, npcZ + 2.0f, npcZ - 2.0f, instanceId);
			if (!Float.isNaN(geoNpcZ)) {
				baseNpcZ = geoNpcZ;
			}
		}

		boolean hasPathGrid = pathDat.temGrade(worldId);
		boolean hasNav = !hasPathGrid && nav.hasNavMap(worldId);

		float frontAngleDeg = PositionUtil.convertHeadingToAngle(npcHeading);
		float idealRadius = Math.max(1.5f, Math.min(2.6f, 1.3f + Math.max(0.2f, npcRadius)));
		float[] candidateRadii = { idealRadius, 2.2f, 2.8f, MAX_QUEST_TELEPORT_RADIUS, 1.4f };

		SafeTeleportSpot relaxedFallback = null;

		for (float radius : candidateRadii) {
			if (radius > MAX_QUEST_TELEPORT_RADIUS + 1e-4f) {
				continue;
			}
			for (float offsetDeg : QUEST_TELEPORT_ANGLE_OFFSETS_DEG) {
				double rad = Math.toRadians(frontAngleDeg + offsetDeg);
				float cx = npcX + (float) Math.cos(rad) * radius;
				float cy = npcY + (float) Math.sin(rad) * radius;

				// 1. Resolve altura do terreno/superfície em (cx, cy)
				float cz = baseNpcZ;
				if (hasGeo) {
					float gz = geo.getZ(worldId, cx, cy, baseNpcZ + 2.0f, baseNpcZ - 2.0f, instanceId);
					if (Float.isNaN(gz)) {
						// Se o mapa não possui malha Geo carregada, checa se o próprio NPC retornou NaN
						float probeNpc = geo.getZ(worldId, npcX, npcY, baseNpcZ + 2.0f, baseNpcZ - 2.0f, instanceId);
						if (!Float.isNaN(probeNpc)) {
							continue; // mapa tem Geo mas este candidato está fora do chão / no vazio
						}
					} else {
						cz = gz;
					}
				}

				// 2. Valida variação vertical e inclinação (evita penhascos, telhados e rampas íngremes)
				float zDelta = Math.abs(cz - baseNpcZ);
				if (zDelta > MAX_QUEST_TELEPORT_Z_DELTA) {
					continue;
				}
				if (radius > 0.1f && (zDelta / radius) > MAX_QUEST_TELEPORT_SLOPE) {
					continue;
				}

				byte facingNpc = computeHeadingTowards(cx, cy, npcX, npcY);
				if (relaxedFallback == null) {
					relaxedFallback = new SafeTeleportSpot(cx, cy, cz, facingNpc);
				}

				// 3. Valida superfície caminhável na grade PathDat ou NavMesh
				if (hasPathGrid) {
					float gridZ = pathDat.pisoZ(worldId, cx, cy, cz);
					if (Float.isNaN(gridZ) || Math.abs(gridZ - cz) > 1.2f) {
						continue;
					}
					if (!pathDat.retaAndavel(worldId, cx, cy, gridZ, npcX, npcY, baseNpcZ)) {
						continue;
					}
					cz = gridZ;
				} else if (hasNav) {
					if (!nav.isWalkablePoint(worldId, cx, cy, cz)) {
						continue;
					}
				}

				// 4. Valida linha desobstruída até o NPC (sem paredes, pilares, grades ou balcões) + folga local do corpo
				if (hasGeo) {
					if (!geo.canPass(worldId, cx, cy, cz + 1.0f, npcX, npcY, baseNpcZ + 1.0f, radius, instanceId)) {
						continue;
					}
					if (!geo.canPassPhysical(worldId, cx, cy, cz + 0.6f, npcX, npcY, baseNpcZ + 0.6f, radius, instanceId)) {
						continue;
					}
					if (!hasBodyClearance(geo, worldId, instanceId, cx, cy, cz + 0.8f)) {
						continue;
					}
				}

				return new SafeTeleportSpot(cx, cy, cz, facingNpc);
			}
		}

		if (relaxedFallback != null) {
			return relaxedFallback;
		}
		byte fallbackHeading = (byte) (((npcHeading & 0xFF) + 60) % 120);
		return new SafeTeleportSpot(npcX, npcY, baseNpcZ, fallbackHeading);
	}

	private static boolean hasBodyClearance(GeoService geo, int worldId, int instanceId, float x, float y, float z) {
		return geo.canPassPhysical(worldId, x, y, z, x + BODY_CLEARANCE_RADIUS, y, z, BODY_CLEARANCE_RADIUS, instanceId)
			&& geo.canPassPhysical(worldId, x, y, z, x - BODY_CLEARANCE_RADIUS, y, z, BODY_CLEARANCE_RADIUS, instanceId)
			&& geo.canPassPhysical(worldId, x, y, z, x, y + BODY_CLEARANCE_RADIUS, z, BODY_CLEARANCE_RADIUS, instanceId)
			&& geo.canPassPhysical(worldId, x, y, z, x, y - BODY_CLEARANCE_RADIUS, z, BODY_CLEARANCE_RADIUS, instanceId);
	}

	public static void teleportToNpc(Player player, int npcId) {
		SpawnSearchResult searchResult = DataManager.SPAWNS_DATA.getFirstSpawnByNpcId(player.getWorldId(), npcId);

		if (searchResult == null) {
			log.warn("No npc spawn found for : " + npcId);
			return;
		}

		SpawnSpotTemplate spot = searchResult.getSpot();
		NpcTemplate npcTemplate = DataManager.NPC_DATA.getNpcTemplate(npcId);
		float npcRadius = npcTemplate == null ? 1 : npcTemplate.getBoundRadius().getFront(); // StaticObject has no npcTemplate since it's no npc
		WorldMapInstance instance;
		if (player.getWorldId() == searchResult.getWorldId())
			instance = player.getPosition().getWorldMapInstance();
		else if (World.getInstance().getWorldMap(searchResult.getWorldId()).isInstanceType())
			instance = InstanceService.getOrRegisterInstance(searchResult.getWorldId(), player);
		else
			instance = World.getInstance().getWorldMap(searchResult.getWorldId()).getMainWorldMapInstance();

		SafeTeleportSpot safe = resolveSafeNpcTeleportPosition(
			searchResult.getWorldId(), instance.getInstanceId(),
			spot.getX(), spot.getY(), spot.getZ(), spot.getHeading(), npcRadius);

		teleportTo(player, instance, safe.x(), safe.y(), safe.z(), safe.heading(), TeleportAnimation.NONE);
	}

	/**
	 * Teleporta o jogador para próximo de um NPC em outro mapa (ou no mesmo mapa) usando resolução inteligente
	 * com verificação de colisão, terreno e orientação voltada ao NPC.
	 */
	public static void teleportToNpcInWorld(Player player, int worldId, int npcId, TeleportAnimation animation) {
		SpawnSearchResult searchResult = DataManager.SPAWNS_DATA.getFirstSpawnByNpcId(worldId, npcId);
		if (searchResult == null) {
			log.warn("No npc spawn found for npcId={} in worldId={}", npcId, worldId);
			return;
		}
		SpawnSpotTemplate spot = searchResult.getSpot();
		NpcTemplate npcTemplate = DataManager.NPC_DATA.getNpcTemplate(npcId);
		float npcRadius = npcTemplate == null ? 1 : npcTemplate.getBoundRadius().getFront();
		WorldMapInstance instance = World.getInstance().getWorldMap(worldId).isInstanceType()
			? InstanceService.getOrRegisterInstance(worldId, player)
			: World.getInstance().getWorldMap(worldId).getMainWorldMapInstance();

		SafeTeleportSpot safe = resolveSafeNpcTeleportPosition(
			worldId, instance.getInstanceId(),
			spot.getX(), spot.getY(), spot.getZ(), spot.getHeading(), npcRadius);

		teleportTo(player, instance, safe.x(), safe.y(), safe.z(), safe.heading(), animation);
	}

	public static final int WORLD_SANCTUM = 110010000;
	public static final int WORLD_SANCTUM_GATE = 110030000;
	public static final int WORLD_PANDAEMONIUM = 120010000;
	public static final int WORLD_PANDAEMONIUM_ENTRANCE = 120030000;
	public static final int WORLD_LAND_OF_SHADOWS = 390000000;

	public static boolean isTutorialEntryMap(int worldId) {
		return worldId == WORLD_SANCTUM_GATE || worldId == WORLD_PANDAEMONIUM_ENTRANCE;
	}

	/**
	 * Returns true once the player has left the initial tutorial gate / Land of Shadows intro and reached the normal capital.
	 */
	public static boolean hasCompletedTutorialIntro(Player player) {
		if (player == null) {
			return false;
		}
		if (player.getQuestStateList() != null) {
			int questId = player.getRace() == Race.ELYOS ? 10153 : 20153;
			QuestState qs = player.getQuestStateList().getQuestState(questId);
			if (qs != null) {
				if (qs.getStatus() == QuestStatus.COMPLETE || qs.getStatus() == QuestStatus.REWARD) {
					return true;
				}
				if (qs.getStatus() == QuestStatus.START && qs.getQuestVarById(0) >= 3) {
					return true;
				}
			}
		}
		int worldId = player.getWorldId();
		return player.getLevel() >= 5 && worldId != 0 && !isTutorialEntryMap(worldId) && worldId != WORLD_LAND_OF_SHADOWS;
	}

	/**
	 * Canonical post-tutorial capital bind point matching official Classic 5.0 (Sanctum 110010000 / Pandaemonium 120010000).
	 */
	public static BindPointPosition createNormalCapitalBindPoint(Race race) {
		if (race == Race.ASMODIANS) {
			// Verified from official Classic 5.0 PCAP (Revenant Lv 28 S_BIND_POINT): 120010000 (1665.0, 1400.0, 194.7)
			return new BindPointPosition(WORLD_PANDAEMONIUM, 1665.0f, 1400.0f, 194.7f, (byte) 0);
		}
		// Normal Sanctum entrance square (110010000) mirroring Pandaemonium post-tutorial bind
		return new BindPointPosition(WORLD_SANCTUM, 1313.25f, 1512.011f, 568.107f, (byte) 58);
	}

	/**
	 * Ensures a player who has exited or completed the tutorial is bound to the normal capital (110010000/120010000)
	 * rather than null or the pre-tutorial gate maps (110030000/120030000). Never overwrites a valid normal-world bind point.
	 */
	public static boolean ensureNormalCapitalBindPoint(Player player, boolean sendPacket) {
		if (player == null || player.getRace() == null) {
			return false;
		}
		BindPointPosition current = player.getBindPoint();
		if (current != null && !isTutorialEntryMap(current.getMapId()) && current.getMapId() != WORLD_LAND_OF_SHADOWS) {
			return false;
		}
		BindPointPosition capitalBind = createNormalCapitalBindPoint(player.getRace());
		capitalBind.setPersistentState(PersistentState.NEW);
		player.setBindPoint(capitalBind);
		if (player.getObjectId() > 0 && player.isOnline()) {
			PlayerBindPointDAO.store(player);
		}
		if (sendPacket && player.getClientConnection() != null) {
			sendObeliskBindPoint(player);
		}
		return true;
	}

	/**
	 * Resolves the effective bind point for returns, revives, obelisk UI and invalid-position fallbacks.
	 * Post-tutorial players NEVER fall back to pre-tutorial gate maps (110030000/120030000).
	 */
	public static BindPointPosition resolveEffectiveBindPoint(Player player) {
		if (player == null) {
			return null;
		}
		boolean postTutorial = hasCompletedTutorialIntro(player);
		if (postTutorial) {
			ensureNormalCapitalBindPoint(player, false);
		}
		BindPointPosition bind = player.getBindPoint();
		if (bind != null) {
			return bind;
		}
		if (!postTutorial && DataManager.PLAYER_INITIAL_DATA != null) {
			PlayerInitialData.LocationData start = DataManager.PLAYER_INITIAL_DATA.getSpawnLocation(player.getRace());
			if (start != null) {
				return new BindPointPosition(start.getMapId(), start.getX(), start.getY(), start.getZ(), start.getHeading());
			}
		}
		return createNormalCapitalBindPoint(player.getRace());
	}

	/**
	 * This method will send the set bind point packet
	 */
	public static void sendObeliskBindPoint(Player player) {
		BindPointPosition bplist = resolveEffectiveBindPoint(player);
		if (bplist == null) {
			return;
		}
		PacketSendUtility.sendPacket(player, new SM_BIND_POINT_INFO(bplist.getMapId(), bplist.getX(), bplist.getY(), bplist.getZ()));
	}

	public static void sendKiskBindPoint(Player player) {
		if (player.getKisk() != null)
			PacketSendUtility.sendPacket(player, new SM_BIND_POINT_INFO(player.getKisk()));
	}

	public static void moveToBindLocation(Player player) {
		BindPointPosition bplist = resolveEffectiveBindPoint(player);
		if (bplist == null) {
			return;
		}
		teleportTo(player, bplist.getMapId(), bplist.getX(), bplist.getY(), bplist.getZ(), bplist.getHeading());
	}

	public static void moveToTargetWithDistance(VisibleObject object, Player player, int direction, int distance) {
		double radian = Math.toRadians(PositionUtil.convertHeadingToAngle(object.getHeading()));
		float x0 = object.getX();
		float y0 = object.getY();
		float x1 = (float) (Math.cos(Math.PI * direction + radian) * distance);
		float y1 = (float) (Math.sin(Math.PI * direction + radian) * distance);
		teleportTo(player, object.getWorldId(), x0 + x1, y0 + y1, object.getZ());
	}

	public static void moveToInstanceExit(Player player, int worldId, Race race) {
		InstanceExit instanceExit = DataManager.INSTANCE_EXIT_DATA.getInstanceExit(worldId, race);
		if (instanceExit != null && InstanceService.instanceExists(instanceExit.getExitWorld(), 1)) {
			teleportTo(player, instanceExit.getExitWorld(), instanceExit.getX(), instanceExit.getY(), instanceExit.getZ(), instanceExit.getH());
		} else {
			if (instanceExit == null)
				log.warn("No instance exit found for race: " + race + " " + worldId);
			moveToBindLocation(player);
		}
	}

	public static boolean canUseTeleportScroll(Player player, String portalName, int worldId, boolean notify) {
		if (player == null || portalName == null) {
			return false;
		}
		PortalScroll template = DataManager.PORTAL2_DATA.getPortalScroll(portalName);
		if (template == null || template.getPortalPath() == null) {
			return false;
		}
		PortalPath portalPath = template.getPortalPath();
		PortalLoc loc = DataManager.PORTAL_LOC_DATA.getPortalLoc(portalPath.getLocId());
		if (loc == null) {
			return false;
		}
		int destWorldId = loc.getWorldId() > 0 ? loc.getWorldId() : worldId;
		if (!AdminConfig.canBypassEntryRequirements(player)) {
			if (portalPath.getRace() != null && portalPath.getRace() != Race.PC_ALL && player.getRace() != portalPath.getRace()) {
				if (notify) {
					PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MOVE_PORTAL_ERROR_INVALID_RACE());
				}
				return false;
			}
			int requiredLevel = Math.max(portalPath.getMinLevel(), getWorldMinEntryLevel(destWorldId));
			if (requiredLevel > 0 && player.getLevel() < requiredLevel) {
				if (notify) {
					PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_CANT_INSTANCE_ENTER_LEVEL());
				}
				return false;
			}
		}
		return true;
	}

	public static boolean useTeleportScroll(Player player, String portalName, int worldId) {
		PortalScroll template = DataManager.PORTAL2_DATA.getPortalScroll(portalName);
		if (template == null) {
			log.warn("No portal template found for: " + portalName + " " + worldId);
			return false;
		}

		Race playerRace = player.getRace();
		PortalPath portalPath = template.getPortalPath();
		if (portalPath == null) {
			log.warn("No portal scroll for " + playerRace + " on: " + portalName + " " + worldId);
			return false;
		}
		PortalLoc loc = DataManager.PORTAL_LOC_DATA.getPortalLoc(portalPath.getLocId());
		if (loc == null) {
			log.warn("No portal loc for locId " + portalPath.getLocId());
			return false;
		}
		if (!canUseTeleportScroll(player, portalName, worldId, true)) {
			return false;
		}
		teleportTo(player, worldId, loc.getX(), loc.getY(), loc.getZ());
		return true;
	}

	public static void changeChannel(Player player, int channel) {
		World.getInstance().setPosition(player, player.getWorldId(), channel + 1, player.getX(), player.getY(), player.getZ(), player.getHeading());
		player.getController().startProtectionActiveTask();
		PacketSendUtility.sendPacket(player, new SM_CHANNEL_INFO(player.getPosition()));
		PacketSendUtility.sendPacket(player, new SM_PLAYER_SPAWN(player));
		PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_TELEPORT_ZONECHANNEL(channel));
	}

	public static void setEventPos(WorldPosition pos, Race race) {
		if (race == Race.ELYOS) {
			eventPosElyos = new double[] { pos.getMapId(), pos.getInstanceId(), pos.getX(), pos.getY(), pos.getZ(), pos.getHeading() };
			log.info("elyos: mapId: " + pos.getMapId() + ", instanceId: " + (int) eventPosElyos[1] + ", X: " + eventPosElyos[2] + ", Y: " + eventPosElyos[3]
				+ ", Z: " + eventPosElyos[4] + ", H: " + (byte) eventPosElyos[5]);
		} else if (race == Race.ASMODIANS) {
			eventPosAsmodians = new double[] { pos.getWorldMapInstance().getMapId(), pos.getInstanceId(), pos.getX(), pos.getY(), pos.getZ(),
				pos.getHeading() };
			log.info("asmo: mapId: " + pos.getMapId() + ", instanceId: " + (int) eventPosAsmodians[1] + ", X: " + eventPosAsmodians[2] + ", Y: "
				+ eventPosAsmodians[3] + ", Z: " + eventPosAsmodians[4] + ", H: " + (byte) eventPosAsmodians[5]);
		}
	}

	public static void teleportToEvent(Player player) {
		double[] pos = null;
		if (player.getRace() == Race.ELYOS)
			pos = eventPosElyos;
		else if (player.getRace() == Race.ASMODIANS)
			pos = eventPosAsmodians;

		if (pos == null)
			moveToBindLocation(player);
		else
			teleportTo(player, (int) pos[0], (int) pos[1], (float) pos[2], (float) pos[3], (float) pos[4], (byte) pos[5], TeleportAnimation.FADE_OUT_BEAM);
	}

	/**
	 * Sends a teleport request to the player. He will only be teleported to the Npc if he accepts the request.
	 * 
	 * @return True, if the request was sent. False if he already had an active teleport request.
	 */
	public static boolean sendTeleportRequest(Player player, int npcId) {
		int questionMsgId = 905097; // You will be teleported to %0 Continue?
		RequestResponseHandler<Creature> handler = new RequestResponseHandler<>(null) {

			@Override
			public void acceptRequest(Creature requester, Player responder) {
				teleportToNpc(responder, npcId);
			}
		};

		if (!player.getResponseRequester().putRequest(questionMsgId, handler))
			return false;
		PacketSendUtility.sendPacket(player, new SM_QUESTION_WINDOW(questionMsgId, 0, 0, DataManager.NPC_DATA.getNpcTemplate(npcId).getL10n()));
		return true;
	}

	private static class SpawnTask implements Runnable {

		private final Player player;
		private final int worldId, instanceId;
		private final float x, y, z;
		private final byte h;
		private final TeleportAnimation animation;

		public SpawnTask(Player player, int worldId, int instanceId, float x, float y, float z, byte h, TeleportAnimation animation) {
			this.player = player;
			this.worldId = worldId;
			this.instanceId = instanceId;
			this.x = x;
			this.y = y;
			this.z = z;
			this.h = h;
			this.animation = animation;
		}

		@Override
		public void run() {
			if (player.isSpawned())
				return;

			if (animation != TeleportAnimation.NONE) { // this is a delayed teleport (triggered after animation end)
				if (player.isDead() || !InstanceService.instanceExists(worldId, instanceId)) { // instance might be destroyed after animation end if unlucky
					PacketSendUtility.sendPacket(player, new SM_PLAYER_INFO(player));
					World.getInstance().spawn(player);
					return;
				}
				abortPlayerActions(player);
			}

			int currentWorldId = player.getWorldId();
			int currentInstance = player.getInstanceId();
			boolean changingInstance = currentWorldId != worldId || currentInstance != instanceId;
			boolean hadTransformation = player.getTransformModel().isActive();
			boolean hadInstanceLeave = false;
			if (changingInstance) {
				hadInstanceLeave = DataManager.WORLD_MAPS_DATA.getTemplate(currentWorldId).isInstance();
				InstanceService.onLeaveInstance(player);
				if (currentWorldId != worldId) {
					NavData.getInstance().onPlayerLeaveMap(currentWorldId);
					NavData.getInstance().onPlayerEnterMap(worldId);
				}
			}
			World.getInstance().setPosition(player, worldId, instanceId, x, y, z, h);
			World.getInstance().setPosition(player.getPet(), worldId, instanceId, x, y, z, h);

			player.setPortAnimation(animation.getDefaultArrivalAnimation());
			if (!changingInstance) {
				// instant teleport when map is the same
				spawnOnSameMap(player);
			} else {
				// Official Classic 5.0 map-transition sequence (verified in Phoenix & Sorcerer tutorial PCAPs):
				// 1. SM_CHANNEL_INFO
				// 2. SM_STATUPDATE_HP / SM_STATUPDATE_MP + SM_TRANSFORM reset (unmounts ShapeChange skill panel BEFORE S_WORLD!)
				// 3. SM_PLAYER_SPAWN (S_WORLD)
				// 4. SM_ABNORMAL_STATE(BUFF) + SM_CLASS_SKILL_STACK_INFO (resets class markers e.g. Phoenix boost markers)
				PacketSendUtility.sendPacket(player, new SM_CHANNEL_INFO(player.getPosition()));
				if (hadInstanceLeave) {
					player.getLifeStats().synchronizeWithMaxStats();
					PacketSendUtility.sendPacket(player, new SM_STATUPDATE_HP(player.getLifeStats().getCurrentHp(), player.getGameStats().getMaxHp().getCurrent()));
					PacketSendUtility.sendPacket(player, new SM_STATUPDATE_MP(player.getLifeStats().getCurrentMp(), player.getGameStats().getMaxMp().getCurrent()));
					if (hadTransformation && !player.getTransformModel().isActive()) {
						PacketSendUtility.sendPacket(player, new SM_TRANSFORM(player));
					}
				}
				PacketSendUtility.sendPacket(player, new SM_PLAYER_SPAWN(player));
				if (hadInstanceLeave) {
					int buffSlot = com.aionemu.gameserver.skillengine.model.SkillTargetSlot.BUFF.getId();
					PacketSendUtility.sendPacket(player, new SM_ABNORMAL_STATE(
						player.getEffectController().getAbnormalEffectsToTargetSlot(buffSlot),
						player.getEffectController().getAbnormals(), buffSlot));
					player.getEffectController().sendClassSkillStackInfo();
				}
				if (DataManager.WORLD_MAPS_DATA.getTemplate(worldId).isInstance() && !WorldMapType.isPersonal(worldId))
					PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_INSTANCE_DUNGEON_OPENED_FOR_SELF(worldId));
			}
			if (player.isLegionMember() && player.getLegionMember().getWorldId() != worldId)
				LegionService.getInstance().updateMemberInfo(player);
		}

	}
}
