package quest.sanctum;

import static com.aionemu.gameserver.model.DialogAction.*;

import com.aionemu.gameserver.model.DialogPage;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.questEngine.handlers.AbstractQuestHandler;
import com.aionemu.gameserver.questEngine.model.QuestEnv;
import com.aionemu.gameserver.questEngine.model.QuestState;
import com.aionemu.gameserver.questEngine.model.QuestStatus;

/**
 * Classic 5.0 Memories Armor-to-Outfit Exchange Quest 19100.
 *
 * @author Lost Academy Group
 */
public class _19100EliteGuardianSquadLeadersMemories extends AbstractQuestHandler {

	private static final int NPC_ID = 203387;
	private static final int[][] ARMOR_SETS = {
		{ 110100994, 111100887, 112100845, 113100900, 114100926 },
		{ 110300943, 111300892, 112300843, 113300913, 114300947 },
		{ 110500911, 111500878, 112500830, 113500883, 114500890 },
		{ 110600891, 111600870, 112600845, 113600854, 114600849 }
	};
	private static final int[] FAIL_PAGES = { SELECT1_1, SELECT1_2, SELECT1_3, SELECT1_4 };

	public _19100EliteGuardianSquadLeadersMemories() {
		super(19100);
	}

	@Override
	public void register() {
		qe.registerQuestNpc(NPC_ID).addOnQuestStart(questId);
		qe.registerQuestNpc(NPC_ID).addOnTalkEvent(questId);
	}

	@Override
	public boolean onDialogEvent(QuestEnv env) {
		Player player = env.getPlayer();
		QuestState qs = player.getQuestStateList().getQuestState(questId);
		int dialogActionId = env.getDialogActionId();
		if (env.getTargetId() != NPC_ID) {
			return false;
		}
		if (qs == null || qs.isStartable()) {
			if (dialogActionId == QUEST_SELECT) {
				return sendQuestDialog(env, 4762);
			}
			return sendQuestStartDialog(env);
		}
		if (qs.getStatus() == QuestStatus.START) {
			switch (dialogActionId) {
				case QUEST_SELECT:
					return sendQuestDialog(env, 1011);
				case SELECT1_1_1:
				case SELECT1_2_1:
				case SELECT1_3_1:
				case SELECT1_4_1:
					return sendQuestDialog(env, dialogActionId);
				case SETPRO1:
					return handleExchange(env, qs, 0);
				case SETPRO2:
					return handleExchange(env, qs, 1);
				case SETPRO3:
					return handleExchange(env, qs, 2);
				case SETPRO4:
					return handleExchange(env, qs, 3);
			}
		} else if (qs.getStatus() == QuestStatus.REWARD) {
			return sendQuestEndDialog(env);
		}
		return false;
	}

	private boolean handleExchange(QuestEnv env, QuestState qs, int setIdx) {
		Player player = env.getPlayer();
		int[] items = ARMOR_SETS[setIdx];
		for (int itemId : items) {
			if (player.getInventory().getItemCountByItemId(itemId) < 1) {
				return sendQuestDialog(env, FAIL_PAGES[setIdx]);
			}
		}
		for (int itemId : items) {
			removeQuestItem(env, itemId, 1);
		}
		qs.setStatus(QuestStatus.REWARD);
		qs.setRewardGroup(setIdx);
		updateQuestStatus(env);
		return sendQuestDialog(env, DialogPage.getRewardPageByIndex(setIdx).id());
	}
}
