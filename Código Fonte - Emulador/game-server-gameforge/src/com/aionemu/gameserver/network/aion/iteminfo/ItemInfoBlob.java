package com.aionemu.gameserver.network.aion.iteminfo;

import java.nio.ByteBuffer;
import java.util.ArrayList;
import java.util.List;

import com.aionemu.gameserver.model.gameobjects.Item;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.stats.calc.functions.IStatFunction;
import com.aionemu.gameserver.model.stats.calc.functions.StatFunction;
import com.aionemu.gameserver.model.templates.item.ItemTemplate;
import com.aionemu.gameserver.model.templates.item.enums.ArmorType;
import com.aionemu.gameserver.model.templates.item.enums.ItemGroup;
import com.aionemu.gameserver.network.PacketWriteHelper;

/**
 * ItemInfoBlob - Canonico Aion Classic 5.0 (EU).
 * Alinhado com o PCAP oficial e comprovado no 7 - BACKUP EMULADOR.
 *
 * @author Lost Academy Group
 */
public class ItemInfoBlob extends PacketWriteHelper {

	private final Player player;
	private final Item item;
	private final List<ItemBlobEntry> itemBlobEntries = new ArrayList<>();

	public ItemInfoBlob(Player player, Item item) {
		this.player = player;
		this.item = item;
	}

	@Override
	public void writeMe(ByteBuffer buf) {
		writeH(buf, size());
		for (ItemBlobEntry ent : itemBlobEntries)
			ent.writeMe(buf);
	}

	public void addBlobEntry(ItemBlobType type) {
		ItemBlobEntry ent = type.newBlobEntry();
		ent.setOwner(player, item, null);
		itemBlobEntries.add(ent);
	}

	public void addBonusBlobEntry(IStatFunction modifier) {
		ItemBlobEntry ent = ItemBlobType.STAT_BONUSES.newBlobEntry();
		ent.setOwner(player, item, modifier);
		itemBlobEntries.add(ent);
	}

	public static ItemBlobEntry newBlobEntry(ItemBlobType type, Player player, Item item) {
		if (type == ItemBlobType.STAT_BONUSES)
			throw new UnsupportedOperationException();
		ItemBlobEntry ent = type.newBlobEntry();
		ent.setOwner(player, item, null);
		return ent;
	}

	public static ItemInfoBlob getFullBlob(Player player, Item item) {
		ItemInfoBlob blob = new ItemInfoBlob(player, item);
		ItemTemplate itemTemplate = item.getItemTemplate();

		// 5.0: o blob completo nunca leva o conditioning (0x10), nem em item com pontos; os pontos vão só no S 0x1D de 11 b (login, janela
		// da Sanctification e carga). Com o bloco aqui o cliente lia o blob deslocado e mostrava o item como embrulhado.
		if (item.hasFusionedItem() || itemTemplate.isTwoHandWeapon()) {
			blob.addBlobEntry(ItemBlobType.COMPOSITE_ITEM);
		}

		boolean isEquipable = itemTemplate.isArmor() || itemTemplate.isWeapon() || itemTemplate.isStigma()
			|| (itemTemplate.getItemGroup() != null && itemTemplate.getItemGroup().getValidEquipmentSlots() != 0);

		if (isEquipable || item.isEquipped()) {
			// 0x06 EQUIPPED_SLOT
			blob.addBlobEntry(ItemBlobType.EQUIPPED_SLOT);

			// SLOT INFO
			if (itemTemplate.getItemGroup() == ItemGroup.WING) {
				blob.addBlobEntry(ItemBlobType.SLOTS_WING);
			} else if (itemTemplate.isArmor()) {
				if (itemTemplate.getItemGroup().getArmorType() == ArmorType.ACCESSORY) {
					blob.addBlobEntry(ItemBlobType.SLOTS_ACCESSORY);
				} else {
					blob.addBlobEntry(ItemBlobType.SLOTS_ARMOR);
				}
			} else if (itemTemplate.isWeapon()) {
				blob.addBlobEntry(ItemBlobType.SLOTS_WEAPON);
			} else if (itemTemplate.isStigma()) {
				blob.addBlobEntry(ItemBlobType.STIGMA_INFO);
			}

			// 0x0B MANA_SOCKETS (441 bytes canonico no 5.0)
			blob.addBlobEntry(ItemBlobType.MANA_SOCKETS);
			// 0x12 EXTRA_INFO (2 bytes canonico no 5.0)
			blob.addBlobEntry(ItemBlobType.EXTRA_INFO);

			List<StatFunction> allModifiers = itemTemplate.getModifiers();
			if (allModifiers != null) {
				for (IStatFunction modifier : allModifiers) {
					if (modifier.isBonus() && !modifier.hasConditions()) {
						blob.addBonusBlobEntry(modifier);
					}
				}
			}
		} else if (itemTemplate.getItemGroup() == ItemGroup.STIGMA_SHARD) {
			blob.addBlobEntry(ItemBlobType.STIGMA_SHARD);
		}

		// 0x00 GENERAL_INFO (33 bytes canonico no 5.0)
		blob.addBlobEntry(ItemBlobType.GENERAL_INFO);
		return blob;
	}

	public List<ItemBlobEntry> getBlobEntries() {
		return itemBlobEntries;
	}

	public int size() {
		int totalSize = 0;
		for (ItemBlobEntry ent : itemBlobEntries)
			totalSize += ent.getSize() + 1; // 1 C for blob id
		return totalSize;
	}

	public enum ItemBlobType {
		GENERAL_INFO(0x00) {
			@Override
			ItemBlobEntry newBlobEntry() {
				return new GeneralInfoBlobEntry();
			}
		},
		SLOTS_WEAPON(0x01) {
			@Override
			ItemBlobEntry newBlobEntry() {
				return new WeaponInfoBlobEntry();
			}
		},
		SLOTS_ARMOR(0x02) {
			@Override
			ItemBlobEntry newBlobEntry() {
				return new ArmorInfoBlobEntry();
			}
		},
		SLOTS_SHIELD(0x03) {
			@Override
			ItemBlobEntry newBlobEntry() {
				return new ShieldInfoBlobEntry();
			}
		},
		SLOTS_ACCESSORY(0x04) {
			@Override
			ItemBlobEntry newBlobEntry() {
				return new AccessoryInfoBlobEntry();
			}
		},
		EQUIPPED_SLOT(0x06) {
			@Override
			ItemBlobEntry newBlobEntry() {
				return new EquippedSlotBlobEntry();
			}
		},
		STIGMA_INFO(0x07) {
			@Override
			ItemBlobEntry newBlobEntry() {
				return new StigmaInfoBlobEntry();
			}
		},
		STIGMA_SHARD(0x08) {
			@Override
			ItemBlobEntry newBlobEntry() {
				return new StigmaShardInfoBlobEntry();
			}
		},
		STAT_BONUSES(0x0A) {
			@Override
			ItemBlobEntry newBlobEntry() {
				return new BonusInfoBlobEntry();
			}
		},
		MANA_SOCKETS(0x0B) {
			@Override
			ItemBlobEntry newBlobEntry() {
				return new ManaStoneInfoBlobEntry();
			}
		},
		SLOTS_WING(0x0D) {
			@Override
			ItemBlobEntry newBlobEntry() {
				return new WingInfoBlobEntry();
			}
		},
		COMPOSITE_ITEM(0x0E) {
			@Override
			ItemBlobEntry newBlobEntry() {
				return new CompositeItemBlobEntry();
			}
		},
		CONDITIONING_INFO(0x10) { // 5.0: [obj][H 5][C 0x10][D pontos] no S 0x1D de 11 b (10 de 10 na captura de 2026-10-18 17:22)
			@Override
			ItemBlobEntry newBlobEntry() {
				return new ConditioningInfoBlobEntry();
			}
		},
		EXTRA_INFO(0x12) {
			@Override
			ItemBlobEntry newBlobEntry() {
				return new ExtraInfoBlobEntry();
			}
		};

		private final int entryId;

		ItemBlobType(int entryId) {
			this.entryId = entryId;
		}

		public int getEntryId() {
			return entryId;
		}

		abstract ItemBlobEntry newBlobEntry();
	}
}
