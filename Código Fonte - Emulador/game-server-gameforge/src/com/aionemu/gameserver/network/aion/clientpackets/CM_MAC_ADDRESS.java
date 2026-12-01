package com.aionemu.gameserver.network.aion.clientpackets;

import java.nio.charset.StandardCharsets;
import java.util.HexFormat;
import java.util.Set;

import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.loginserver.LoginServer;

/**
 * @author Lost Academy Team & Durak
 */
public class CM_MAC_ADDRESS extends AionClientPacket {

	private String macAddress, hddSerial;

	public CM_MAC_ADDRESS(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		if (getRemainingBytes() < 3) {
			macAddress = "";
			hddSerial = "";
			return;
		}
		readC(); // unk
		int routeSteps = Math.min(readUH(), Math.min(64, getRemainingBytes() / 4));
		for (int i = 0; i < routeSteps; i++)
			readD(); // ip traceroute
		macAddress = getRemainingBytes() >= 2 ? readS() : "";
		hddSerial = getRemainingBytes() >= 2 ? fixHddSerial(readS()) : "";
		if (getRemainingBytes() >= 4)
			readD(); // local IP
		if (getRemainingBytes() > 0)
			readB(getRemainingBytes());
	}

	@Override
	protected void runImpl() {
		AionConnection con = getConnection();
		con.setMacAddress(macAddress);
		con.setHddSerial(hddSerial);
		LoginServer.getInstance().authenticateClient(con);
	}

	private static String fixHddSerial(String hddSerial) {
		if (!hddSerial.isEmpty() && (hddSerial.length() <= 2 || !hddSerial.matches("[0-9a-zA-Z _-]+"))) {
			// not a serial number string (some clients send weird but deterministic data)
			return "0x" + HexFormat.of().formatHex(hddSerial.getBytes(StandardCharsets.UTF_16LE)).toUpperCase();
		} else if (hddSerial.matches("^[a-zA-Z0-9] [a-zA-Z0-9_-].*|.*[a-zA-Z0-9_-] [a-zA-Z0-9]$")) { // check if second or penultimate char is a space
			return hddSerial.replaceAll("(.)(.)", "$2$1").trim(); // for some reason some clients send switched chars
		}
		return hddSerial.trim();
	}
}
