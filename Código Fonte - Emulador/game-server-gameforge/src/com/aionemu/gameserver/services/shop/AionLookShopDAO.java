package com.aionemu.gameserver.services.shop;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.Statement;
import java.util.ArrayList;
import java.util.List;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.commons.database.DatabaseFactory;

/**
 * JDBC DAO for the unified database-backed Aion Look Shop (aionlook_shop + aionlook_shop_rotation).
 */
public final class AionLookShopDAO {

	private static final Logger log = LoggerFactory.getLogger(AionLookShopDAO.class);

	private static final String CREATE_SHOP_TABLE =
		"CREATE TABLE IF NOT EXISTS `aionlook_shop` (" +
		"  `id` INT NOT NULL AUTO_INCREMENT," +
		"  `item_id` INT NOT NULL," +
		"  `item_count` INT NOT NULL DEFAULT 1," +
		"  `price` INT NOT NULL DEFAULT 100," +
		"  `category` TINYINT NOT NULL DEFAULT 1," +
		"  `sub_type` VARCHAR(16) NOT NULL DEFAULT 'SKIN'," +
		"  `label` TINYINT NOT NULL DEFAULT 0," +
		"  `race` VARCHAR(16) NOT NULL DEFAULT 'ALL'," +
		"  `gender` VARCHAR(16) NOT NULL DEFAULT 'ALL'," +
		"  `player_class` VARCHAR(32) NOT NULL DEFAULT 'ALL'," +
		"  `display_name` VARCHAR(120) NOT NULL DEFAULT ''," +
		"  `visible` TINYINT(1) NOT NULL DEFAULT 1," +
		"  `sold` INT NOT NULL DEFAULT 0," +
		"  PRIMARY KEY (`id`)," +
		"  KEY `idx_shop_visible_cat` (`visible`, `category`, `sub_type`)," +
		"  KEY `idx_shop_race_gender` (`race`, `gender`)" +
		") ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;";

	private static final String CREATE_ROTATION_TABLE =
		"CREATE TABLE IF NOT EXISTS `aionlook_shop_rotation` (" +
		"  `id` INT NOT NULL," +
		"  `cycle_index` BIGINT NOT NULL," +
		"  `cycle_start_ms` BIGINT NOT NULL," +
		"  `seed` BIGINT NOT NULL," +
		"  PRIMARY KEY (`id`)" +
		") ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;";

	public record RotationState(long cycleIndex, long cycleStartMs, long seed) {}

	private AionLookShopDAO() {
	}

	public static void ensureTables() {
		if (DatabaseFactory.isDegraded()) {
			return;
		}
		try (Connection con = DatabaseFactory.getConnection(); Statement st = con.createStatement()) {
			st.execute(CREATE_SHOP_TABLE);
			st.execute(CREATE_ROTATION_TABLE);
		} catch (Exception e) {
			log.error("[AionLookShop] Failed to ensure aionlook_shop tables", e);
		}
	}

	public static List<AionLookGoods> loadVisibleGoods() {
		List<AionLookGoods> list = new ArrayList<>();
		String sql = "SELECT id, item_id, item_count, price, category, sub_type, label, race, gender, player_class, display_name, visible, sold " +
			"FROM aionlook_shop WHERE visible = 1 ORDER BY category ASC, id ASC";
		try (Connection con = DatabaseFactory.getConnection();
			 PreparedStatement ps = con.prepareStatement(sql);
			 ResultSet rs = ps.executeQuery()) {
			while (rs.next()) {
				list.add(new AionLookGoods(
					rs.getInt("id"),
					rs.getInt("item_id"),
					rs.getInt("item_count"),
					rs.getInt("price"),
					rs.getInt("category"),
					AionLookGoods.ShopSubType.fromString(rs.getString("sub_type")),
					rs.getInt("label"),
					rs.getString("race"),
					rs.getString("gender"),
					rs.getString("player_class"),
					rs.getString("display_name"),
					rs.getBoolean("visible"),
					rs.getInt("sold")
				));
			}
		} catch (Exception e) {
			log.error("[AionLookShop] Failed to load aionlook_shop catalog", e);
		}
		return list;
	}

	public static RotationState loadRotationState() {
		String sql = "SELECT cycle_index, cycle_start_ms, seed FROM aionlook_shop_rotation WHERE id = 1";
		try (Connection con = DatabaseFactory.getConnection();
			 PreparedStatement ps = con.prepareStatement(sql);
			 ResultSet rs = ps.executeQuery()) {
			if (rs.next()) {
				return new RotationState(rs.getLong("cycle_index"), rs.getLong("cycle_start_ms"), rs.getLong("seed"));
			}
		} catch (Exception e) {
			log.error("[AionLookShop] Failed to load rotation state", e);
		}
		return null;
	}

	public static void saveRotationState(long cycleIndex, long cycleStartMs, long seed) {
		String sql = "INSERT INTO aionlook_shop_rotation (id, cycle_index, cycle_start_ms, seed) VALUES (1, ?, ?, ?) " +
			"ON DUPLICATE KEY UPDATE cycle_index = VALUES(cycle_index), cycle_start_ms = VALUES(cycle_start_ms), seed = VALUES(seed)";
		try (Connection con = DatabaseFactory.getConnection();
			 PreparedStatement ps = con.prepareStatement(sql)) {
			ps.setLong(1, cycleIndex);
			ps.setLong(2, cycleStartMs);
			ps.setLong(3, seed);
			ps.executeUpdate();
		} catch (Exception e) {
			log.error("[AionLookShop] Failed to save rotation state", e);
		}
	}

	public static void incrementSold(int goodsId, int quantity) {
		if (goodsId <= 0 || quantity <= 0) return;
		String sql = "UPDATE aionlook_shop SET sold = sold + ? WHERE id = ?";
		try (Connection con = DatabaseFactory.getConnection();
			 PreparedStatement ps = con.prepareStatement(sql)) {
			ps.setInt(1, quantity);
			ps.setInt(2, goodsId);
			ps.executeUpdate();
		} catch (Exception e) {
			log.error("[AionLookShop] Failed to increment sold count for goodsId={}", goodsId, e);
		}
	}
}
