package com.aionemu.gameserver.network;

import java.nio.ByteBuffer;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.commons.utils.Rnd;
import com.aionemu.gameserver.network.aion.serverpackets.SM_VERSION_CHECK;

/**
 * @author Lost Academy Team & Durak
 */
public class Crypt {

	private final static Logger log = LoggerFactory.getLogger(Crypt.class);

	/**
	 * Second byte of server packet must be equal to this (Aion Classic 5.0)
	 */
	public final static byte staticServerPacketCode = 0x65;

	/**
	 * Crypt is enabled after first server packet was send.
	 */
	private boolean isEnabled;

	private EncryptionKeyPair packetKey = null;

	/**
	 * Enable crypt key - generate random key that will be used to encrypt second server packet [first one is unencrypted] and decrypt client packets.
	 * This method is called from SM_KEY server packet, that packet sends key to aion client.
	 * 
	 * @return Enciphered key which the client will decipher and use for all future (encrypted) communication
	 */
	public final int enableKey() {
		if (packetKey != null)
			throw new IllegalStateException("Key is already initialized");

		// rnd key - this will be used to encrypt/decrypt packets
		int key = Rnd.nextInt();

		packetKey = new EncryptionKeyPair(key);

		log.debug("new encrypt key: {}", packetKey);

		// enciphered key that will be sent to aion client in SM_KEY packet (Aion Classic 5.0)
		return (key ^ 0xCD92E451) + 0x3FF2CC87;
	}

	public boolean isEnabled() {
		return isEnabled;
	}

	/**
	 * Decrypt client packet from this ByteBuffer.
	 * 
	 * @return true if decryption was successful.
	 */
	public final boolean decrypt(ByteBuffer buf) {
		return packetKey.decrypt(buf);
	}

	/**
	 * Encrypt server packet from this ByteBuffer.
	 */
	public final void encrypt(ByteBuffer buf) {
		if (!isEnabled) {
			// first server packet (SM_KEY) is not encrypted because it sends the enciphered crypt key
			isEnabled = true;
			return;
		}

		packetKey.encrypt(buf);
	}

	/**
	 * Server packet opcode obfuscation (Aion Classic 5.0).
	 */
	public static final int encodeOpcodec(int op) {
		return (op + 0xC4) ^ 0xD4;
	}

	/**
	 * @return Obfuscated server packet opcode
	 */
	public static int encodeServerPacketOpcode(int opcode) {
		return (opcode + 0xC4) ^ 0xD4;
	}

	/**
	 * Client packet opcode obfuscation (Aion Classic 5.0, Game.dll 0x1801D32C0).
	 *
	 * @return Obfuscated wire opcode sent by client
	 */
	public static int encodeClientPacketOpcode(int opcode) {
		return ((((opcode + 0xC4) ^ 0xE5) + 0x0C) ^ 0xDF) & 0xFFFF;
	}

	/**
	 * Exact inverse of Aion Classic 5.0 client opcode obfuscation (Game.dll 0x1801D32C0).
	 *
	 * @return Deobfuscated native client packet opcode
	 */
	public static int decodeClientPacketOpcode(int opcode) {
		return ((((opcode ^ 0xDF) - 0x0C) ^ 0xE5) - 0xC4) & 0xFFFF;
	}
}
