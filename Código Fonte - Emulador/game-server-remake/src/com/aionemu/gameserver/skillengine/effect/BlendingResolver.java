package com.aionemu.gameserver.skillengine.effect;

import java.util.Collection;

/**
 * Resolvedor determinístico de combos de Blending.
 *
 * Verificado na captura oficial do Classic 5.0:
 * A ordem das notas não importa (multiset):
 * - 3x A -> 9000 (AAA)
 * - 2x A + 1x B -> 9001 (AAB)
 * - 2x A + 1x C -> 9002 (AAC)
 * - 3x B -> 9003 (BBB)
 * - 2x B + 1x A -> 9004 (BBA)
 * - 2x B + 1x C -> 9005 (BBC)
 * - 3x C -> 9006 (CCC)
 * - 2x C + 1x A -> 9007 (CCA)
 * - 2x C + 1x B -> 9008 (CCB)
 *
 * @author Lost Academy Group
 */
public final class BlendingResolver {

	private BlendingResolver() {
	}

	public static Integer resolve(Collection<BlendingNote> notes) {
		return resolve(notes, 2);
	}

	public static Integer resolve(Collection<BlendingNote> notes, int liStacks) {
		if (notes == null || notes.size() != 3) {
			return null;
		}
		int a = 0, b = 0, c = 0, e = 0, seal = 0;
		for (BlendingNote note : notes) {
			if (note == null) {
				return null;
			}
			switch (note) {
				case A -> a++;
				case B -> b++;
				case C -> c++;
				case E -> e++;
				case SEAL -> seal++;
			}
		}
		if (a == 3) return BlendingCombo.AAA.getSkillId();
		if (a == 2 && b == 1) return BlendingCombo.AAB.getSkillId();
		if (a == 2 && c == 1) return BlendingCombo.AAC.getSkillId();
		if (b == 3) return BlendingCombo.BBB.getSkillId();
		if (b == 2 && a == 1) return BlendingCombo.BBA.getSkillId();
		if (b == 2 && c == 1) return BlendingCombo.BBC.getSkillId();
		if (c == 3) return BlendingCombo.CCC.getSkillId();
		if (c == 2 && a == 1) return BlendingCombo.CCA.getSkillId();
		if (c == 2 && b == 1) return BlendingCombo.CCB.getSkillId();
		if (e >= 2 && seal >= 1) return resolveDoSkillId(liStacks);
		return null;
	}

	public static int resolveDoSkillId(int liStacks) {
		int level = Math.max(2, Math.min(15, liStacks));
		return 9007 + level;
	}
}
