package com.aionemu.gameserver.model.trade;

import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.templates.item.ItemTemplate;

/**
 * @author Lost Academy Team & Durak
 */
public class TradePSItem {

	private final int itemId;
	private long count;
	private ItemTemplate itemTemplate;
	private int itemObjId;
	private long price;

	public TradePSItem(int itemObjId, int itemId, long count, long price) {
		this.itemId = itemId;
		this.count = count;
		this.setPrice(price);
		this.setItemObjId(itemObjId);
	}

	public int getItemId() {
		return itemId;
	}

	public long getCount() {
		return count;
	}

	public void setCount(long count) {
		this.count = count;
	}

	public ItemTemplate getItemTemplate() {
		if (itemTemplate == null) {
			itemTemplate = DataManager.ITEM_DATA.getItemTemplate(itemId);
		}
		return itemTemplate;
	}

	public void setPrice(long price) {
		this.price = price;
	}

	public long getPrice() {
		return price;
	}

	public void setItemObjId(int itemObjId) {
		this.itemObjId = itemObjId;
	}

	public int getItemObjId() {
		return itemObjId;
	}

	/**
	 * Decreases the count only if it would really decrease and wouldn't become negative
	 */
	public void decreaseCount(long decreaseCount) {
		if (decreaseCount > 0)
			this.count -= Math.min(decreaseCount, count);
	}
}
