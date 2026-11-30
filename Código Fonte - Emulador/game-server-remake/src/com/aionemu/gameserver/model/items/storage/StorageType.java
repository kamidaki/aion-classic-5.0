package com.aionemu.gameserver.model.items.storage;

/**
 * @author Lost Academy Team & Durak
 */
public enum StorageType {
	CUBE(0, 27, 9, 102),
	REGULAR_WAREHOUSE(1, 24, 8),
	ACCOUNT_WAREHOUSE(2, 16, 8),
	LEGION_WAREHOUSE(3, 56, 8),
	PET_BAG_6(32, 6, 6),
	PET_BAG_12(33, 12, 6),
	PET_BAG_18(34, 18, 6),
	PET_BAG_24(35, 24, 6),
	CASH_PET_BAG_12(36, 12, 6),
	CASH_PET_BAG_18(37, 18, 6),
	CASH_PET_BAG_30(38, 30, 6),
	CASH_PET_BAG_24(39, 24, 6),
	PET_BAG_30(40, 30, 6),
	CASH_PET_BAG_26(41, 26, 6),
	CASH_PET_BAG_32(42, 32, 6),
	CASH_PET_BAG_34(43, 34, 6),
	STIGMA(58, 12, 1), // Classic 5.0 Stigma window slots (6 normal + 6 greater)
	STIGMA_ENCHANT(59, 2, 1), // Classic 5.0 Stigma enchant / synthesis slots
	GLOBAL_TRADE(125), // item anunciado na Global Auction House (Classic 5.0): fica no inventory com o vendedor como dono
	BROKER(126),
	MAILBOX(127);

	public static final int PET_BAG_MIN = 32;
	public static final int PET_BAG_MAX = 43;

	private int id;
	private int limit;
	private int length;
	private int specialLimit;

	private StorageType(int id, int limit, int length, int specialLimit) {
		this(id, limit, length);
		this.specialLimit = specialLimit;
	}

	private StorageType(int id, int limit, int length) {
		this(id);
		this.limit = limit;
		this.length = length;
	}

	private StorageType(int id) {
		this.id = id;
	}

	public int getId() {
		return id;
	}

	public int getLimit() {
		return limit;
	}

	public int getLength() {
		return length;
	}

	public int getSpecialLimit() {
		return specialLimit;
	}

	public static StorageType getStorageTypeById(int id) {
		for (StorageType st : values()) {
			if (st.id == id)
				return st;
		}
		return null;
	}

	public static int getStorageId(int limit, int length) {
		for (StorageType st : values()) {
			if (st.limit == limit && st.length == length)
				return st.id;
		}
		return -1;
	}
}
