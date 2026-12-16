package com.aionemu.gameserver.services.sync;

import java.util.ArrayList;
import java.util.Collection;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;

import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.gameobjects.Item;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.stats.calc.functions.StatFunction;
import com.aionemu.gameserver.model.stats.calc.functions.StatRateFunction;
import com.aionemu.gameserver.model.stats.container.StatEnum;
import com.aionemu.gameserver.model.templates.item.ItemTemplate;
import com.aionemu.gameserver.model.templates.item.WeaponStats;
import com.aionemu.gameserver.model.templates.npc.NpcTemplate;
import com.aionemu.gameserver.network.aion.serverpackets.SM_BR_TEMPLATE_SYNC;
import com.aionemu.gameserver.services.l10n.ClientL10n;
import com.aionemu.gameserver.services.shop.AionLookGoods;
import com.aionemu.gameserver.services.shop.AionLookShopService;
import com.aionemu.gameserver.utils.PacketSendUtility;

/**
 * Synchronizes authoritative GameServer XML item stats and strictly localized ENG/BRA
 * item & NPC names into the client's in-memory CItemDesc and StringTable via
 * SM_BR_TEMPLATE_SYNC (0x1E3 / wire 0x273), preserving genuine item level restrictions.
 *
 * @author Lost Academy Group
 */
public final class ClientTemplateSyncService {

	private static final ClientTemplateSyncService INSTANCE = new ClientTemplateSyncService();

	private static final int MAX_ITEMS_PER_PACKET = 24;
	private static final int MAX_STRINGS_PER_PACKET = 30;

	public record BonusAttrEntry(int clientStatId, int encodedValue) {}

	public record ItemSyncEntry(
		int itemId,
		int nameId,
		int level,
		int minDamage,
		int maxDamage,
		int attackRange,
		int attackDelay,
		int hitAccuracy,
		int critical,
		int parry,
		int dodge,
		int magicalSkillBoost,
		int magicalSkillBoostResist,
		int magicalHitAccuracy,
		int criticalDamageBoost,
		int magicalCritical,
		int physicalCritical,
		int block,
		int physicalDefend,
		int magicalResist,
		int damageReduce,
		List<BonusAttrEntry> bonusAttrs,
		String localizedName
	) {}

	public record StringOverrideEntry(int stringId, String text) {}

	private ClientTemplateSyncService() {
	}

	public static ClientTemplateSyncService getInstance() {
		return INSTANCE;
	}

	public static int toClientStatId(StatEnum stat) {
		if (stat == null) {
			return 0;
		}
		return switch (stat) {
			case MAGIC_SKILL_BOOST_RESIST -> 129;
			case CRITICAL_DAMAGE_BOOST -> 136;
			case ALLSPEED -> 103;
			case PVP_ATTACK_RATIO_PHYSICAL -> 111;
			case PVP_DEFEND_RATIO_PHYSICAL -> 112;
			case PVP_ATTACK_RATIO_MAGICAL -> 113;
			case PVP_DEFEND_RATIO_MAGICAL -> 114;
			case PVE_ATTACK_RATIO -> 119;
			case PVE_DEFEND_RATIO -> 120;
			case PVE_ATTACK_RATIO_PHYSICAL -> 121;
			case PVE_DEFEND_RATIO_PHYSICAL -> 122;
			case PVE_ATTACK_RATIO_MAGICAL -> 123;
			case PVE_DEFEND_RATIO_MAGICAL -> 124;
			case PROC_DAMAGE_REDUCE -> 125;
			case PVE_ATTACK_RATIO_BOSS -> 130;
			case MAGICAL_DEFEND -> 28;
			case HEAL_SKILL_BOOST -> 110;
			default -> stat.getItemStoneMask();
		};
	}

	public ItemSyncEntry buildItemSyncEntry(ItemTemplate tpl, boolean english) {
		if (tpl == null) {
			return null;
		}
		// Preserve genuine XML level on GameForge / Remake (never clamp to Lv1!)
		int level = Math.max(1, tpl.getLevel());

		int minDamage = 0, maxDamage = 0, attackRange = 0, attackDelay = 0;
		int hitAccuracy = 0, critical = 0, parry = 0, dodge = 0;
		int magicalSkillBoost = 0, magicalSkillBoostResist = 0, magicalHitAccuracy = 0;
		int criticalDamageBoost = 0, magicalCritical = 0, physicalCritical = 0;
		int block = 0, physicalDefend = 0, magicalResist = 0, damageReduce = 0;

		WeaponStats ws = tpl.getWeaponStats();
		if (ws != null) {
			minDamage = ws.getMinDamage();
			maxDamage = ws.getMaxDamage();
			attackRange = ws.getAttackRange();
			attackDelay = ws.getAttackSpeed();
			hitAccuracy = ws.getPhysicalAccuracy();
			critical = ws.getCritical();
			parry = ws.getParry();
			magicalHitAccuracy = ws.getMagicalAccuracy();
			magicalSkillBoost = ws.getBoostMagicalSkill();
		}

		List<BonusAttrEntry> bonusAttrs = new ArrayList<>();
		List<StatFunction> mods = tpl.getModifiers();
		if (mods != null) {
			for (StatFunction fn : mods) {
				if (fn == null || fn.getName() == null || fn.hasConditions()) {
					continue;
				}
				int val = fn.getValue() * fn.getName().getSign();
				if (!fn.isBonus()) {
					switch (fn.getName()) {
						case PHYSICAL_DEFENSE -> physicalDefend += val;
						case MAGICAL_RESIST -> magicalResist += val;
						case EVASION -> dodge += val;
						case PARRY -> parry += val;
						case BLOCK -> block += val;
						case PHYSICAL_ACCURACY -> hitAccuracy += val;
						case PHYSICAL_CRITICAL -> critical += val;
						case MAGICAL_ACCURACY -> magicalHitAccuracy += val;
						case BOOST_MAGICAL_SKILL -> magicalSkillBoost += val;
						case MAGIC_SKILL_BOOST_RESIST -> magicalSkillBoostResist += val;
						case CRITICAL_DAMAGE_BOOST -> criticalDamageBoost += val;
						case MAGICAL_CRITICAL_RESIST -> magicalCritical += val;
						case PHYSICAL_CRITICAL_RESIST -> physicalCritical += val;
						case DAMAGE_REDUCE -> damageReduce += val;
						default -> {
							int cid = toClientStatId(fn.getName());
							if (cid > 0 && bonusAttrs.size() < 12) {
								bonusAttrs.add(encodeBonus(cid, fn.getValue(), fn instanceof StatRateFunction));
							}
						}
					}
				} else if (bonusAttrs.size() < 12) {
					int cid = toClientStatId(fn.getName());
					if (cid > 0) {
						bonusAttrs.add(encodeBonus(cid, fn.getValue(), fn instanceof StatRateFunction));
					}
				}
			}
		}

		String localizedName = ClientL10n.name(english, tpl);
		return new ItemSyncEntry(
			tpl.getTemplateId(), tpl.getNameId(), level,
			minDamage, maxDamage, attackRange, attackDelay,
			hitAccuracy, critical, parry, dodge,
			magicalSkillBoost, magicalSkillBoostResist, magicalHitAccuracy,
			criticalDamageBoost, magicalCritical, physicalCritical,
			block, physicalDefend, magicalResist, damageReduce,
			bonusAttrs, localizedName
		);
	}

	private static BonusAttrEntry encodeBonus(int clientStatId, int rawValue, boolean isPercent) {
		int mag = Math.max(0, Math.min(0x7FFF, Math.abs(rawValue)));
		int encoded = isPercent ? (mag | 0x8000) : (mag & 0x7FFF);
		return new BonusAttrEntry(clientStatId & 0xFF, encoded & 0xFFFF);
	}

	public void syncInitialTemplates(Player player, boolean resetClientCache) {
		if (player == null || !player.isOnline()) {
			return;
		}
		boolean english = player.isEnglishClient();

		Map<Integer, String> stringOverrides = new LinkedHashMap<>();
		if (DataManager.NPC_DATA != null && player.getPosition() != null && player.getPosition().getWorldMapInstance() != null) {
			player.getPosition().getWorldMapInstance().forEachNpc(npc -> {
				if (npc == null) return;
				NpcTemplate nt = npc.getObjectTemplate();
				if (nt != null && nt.getL10nId() > 0) {
					String loc = ClientL10n.name(english, nt);
					if (loc != null && !loc.isEmpty()) {
						stringOverrides.putIfAbsent(nt.getL10nId(), loc);
					}
				}
			});
		}

		Set<Integer> itemIds = new LinkedHashSet<>();
		if (player.getEquipment() != null) {
			for (Item it : player.getEquipment().getEquippedItems()) {
				if (it != null) itemIds.add(it.getItemId());
			}
		}
		if (player.getInventory() != null) {
			for (Item it : player.getInventory().getItems()) {
				if (it != null) itemIds.add(it.getItemId());
			}
		}
		for (AionLookGoods g : AionLookShopService.getInstance().getActiveCatalogFor(player)) {
			if (g != null && g.getItemId() > 0) itemIds.add(g.getItemId());
		}

		sendBatchedSync(player, itemIds, stringOverrides, resetClientCache);
	}

	public void syncItemsByIds(Player player, Collection<Integer> itemIds) {
		if (player == null || !player.isOnline() || itemIds == null || itemIds.isEmpty()) {
			return;
		}
		sendBatchedSync(player, itemIds, Collections.emptyMap(), false);
	}

	private void sendBatchedSync(Player player, Collection<Integer> itemIds, Map<Integer, String> stringOverrides, boolean resetFirst) {
		boolean english = player.isEnglishClient();
		List<ItemSyncEntry> entries = new ArrayList<>();
		if (DataManager.ITEM_DATA != null && itemIds != null) {
			for (Integer id : itemIds) {
				if (id == null || id <= 0) continue;
				ItemTemplate tpl = DataManager.ITEM_DATA.getItemTemplate(id);
				if (tpl != null) {
					ItemSyncEntry e = buildItemSyncEntry(tpl, english);
					if (e != null) entries.add(e);
				}
			}
		}

		List<StringOverrideEntry> strEntries = new ArrayList<>();
		if (stringOverrides != null) {
			for (Map.Entry<Integer, String> e : stringOverrides.entrySet()) {
				if (e.getKey() != null && e.getKey() > 0 && e.getValue() != null && !e.getValue().isEmpty()) {
					strEntries.add(new StringOverrideEntry(e.getKey(), e.getValue()));
				}
			}
		}

		boolean sentAny = false;
		// Note: flags bit 1 (0x02 = forceLv1) is intentionally 0 on GameForge/Remake!
		for (int i = 0; i < strEntries.size(); i += MAX_STRINGS_PER_PACKET) {
			int to = Math.min(strEntries.size(), i + MAX_STRINGS_PER_PACKET);
			int flags = (!sentAny && resetFirst) ? 0x01 : 0x00;
			PacketSendUtility.sendPacket(player,
				new SM_BR_TEMPLATE_SYNC(flags, Collections.emptyList(), strEntries.subList(i, to)));
			sentAny = true;
		}

		for (int i = 0; i < entries.size(); i += MAX_ITEMS_PER_PACKET) {
			int to = Math.min(entries.size(), i + MAX_ITEMS_PER_PACKET);
			int flags = (!sentAny && resetFirst) ? 0x01 : 0x00;
			PacketSendUtility.sendPacket(player,
				new SM_BR_TEMPLATE_SYNC(flags, entries.subList(i, to), Collections.emptyList()));
			sentAny = true;
		}

		if (!sentAny && resetFirst) {
			PacketSendUtility.sendPacket(player,
				new SM_BR_TEMPLATE_SYNC(0x01, Collections.emptyList(), Collections.emptyList()));
		}
	}
}
