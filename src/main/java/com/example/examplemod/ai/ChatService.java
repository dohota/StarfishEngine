
package com.example.examplemod.ai;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.concurrent.CompletableFuture;

public final class ChatService {

    public static final String MODEL =
            "qwen3.5:4b";

    private static final int MAX_HISTORY = 8;

    private static final String SYSTEM_PROMPT = """
            你叫 Genesis。

            你是 Minecraft 游戏内部的 AI 助手。

            你可以和玩家聊天，解释 Minecraft 游戏机制，
            提供生存建议、建筑建议和编程建议。

            玩家可能使用中文或英文与你交流。
            请使用与玩家相同的语言回答。

            回答应当简洁、准确、自然。

            你目前只能进行文字交流。
            你不能直接控制玩家、修改世界或执行代码。
            不要声称已经执行了实际上没有执行的操作。
            不确定的内容应明确说明。
            """;

    private final OllamaClient ollama =
            new OllamaClient();

    private final Map<UUID, List<OllamaClient.Message>>
            histories = new HashMap<>();

    private boolean busy = false;

    public boolean isBusy() {
        return busy;
    }

    public CompletableFuture<String> ask(
            UUID playerId,
            String prompt
    ) {
        if (busy) {
            throw new IllegalStateException("AI is busy.");
        }

        List<OllamaClient.Message> history =
                histories.computeIfAbsent(
                        playerId,
                        id -> new ArrayList<>()
                );

        List<OllamaClient.Message> request =
                new ArrayList<>();

        request.add(new OllamaClient.Message(
                "system",
                SYSTEM_PROMPT
        ));

        request.addAll(history);

        request.add(new OllamaClient.Message(
                "user",
                prompt
        ));

        CompletableFuture<String> future =
                ollama.chat(MODEL, request);

        busy = true;

        return future;
    }

    public void finish(
            UUID playerId,
            String prompt,
            String reply
    ) {
        busy = false;

        if (reply == null) {
            return;
        }

        List<OllamaClient.Message> history =
                histories.computeIfAbsent(
                        playerId,
                        id -> new ArrayList<>()
                );

        history.add(new OllamaClient.Message(
                "user",
                prompt
        ));

        history.add(new OllamaClient.Message(
                "assistant",
                reply
        ));

        while (history.size() > MAX_HISTORY) {
            history.remove(0);
            history.remove(0);
        }
    }

    public void clear(UUID playerId) {
        histories.remove(playerId);
    }

    public int historySize(UUID playerId) {
        return histories
                .getOrDefault(playerId, List.of())
                .size();
    }
}
