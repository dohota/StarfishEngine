
package com.example.examplemod.command;

import com.example.examplemod.ai.ChatService;

import com.mojang.brigadier.arguments.StringArgumentType;
import com.mojang.brigadier.exceptions.CommandSyntaxException;

import net.minecraft.ChatFormatting;
import net.minecraft.commands.CommandSourceStack;
import net.minecraft.commands.Commands;
import net.minecraft.network.chat.Component;
import net.minecraft.server.MinecraftServer;
import net.minecraft.server.level.ServerPlayer;

import net.neoforged.neoforge.event.RegisterCommandsEvent;
import net.neoforged.neoforge.event.server.ServerStoppingEvent;

import java.util.HashMap;
import java.util.Map;
import java.util.UUID;

public final class GenesisCommands {

    private static final Map<MinecraftServer, ChatService>
            SERVICES = new HashMap<>();

    private static ChatService service(
            MinecraftServer server
    ) {
        return SERVICES.computeIfAbsent(
                server,
                key -> new ChatService()
        );
    }

    public static void register(
            RegisterCommandsEvent event
    ) {
        event.getDispatcher().register(

                Commands.literal("genesis")

                        .requires(source ->
                                source.hasPermission(2))

                        .executes(context ->
                                help(context.getSource()))

                        .then(
                                Commands.literal("chat")
                                        .then(
                                                Commands.argument(
                                                        "message",
                                                        StringArgumentType
                                                                .greedyString()
                                                ).executes(context ->
                                                        chat(
                                                                context.getSource(),
                                                                StringArgumentType
                                                                        .getString(
                                                                                context,
                                                                                "message"
                                                                        )
                                                        )
                                                )
                                        )
                        )

                        .then(
                                Commands.literal("clear")
                                        .executes(context ->
                                                clear(context.getSource()))
                        )

                        .then(
                                Commands.literal("status")
                                        .executes(context ->
                                                status(context.getSource()))
                        )
        );
    }

    private static int help(
            CommandSourceStack source
    ) {
        source.sendSystemMessage(Component.literal(
                "=== Genesis AI ==="
        ).withStyle(ChatFormatting.GOLD));

        source.sendSystemMessage(Component.literal(
                "/genesis chat <message>"
        ));

        source.sendSystemMessage(Component.literal(
                "/genesis clear"
        ));

        source.sendSystemMessage(Component.literal(
                "/genesis status"
        ));

        return 1;
    }

    private static int chat(
            CommandSourceStack source,
            String message
    ) throws CommandSyntaxException {

        ServerPlayer player =
                source.getPlayerOrException();

        MinecraftServer server =
                source.getServer();

        UUID playerId = player.getUUID();

        ChatService chatService = service(server);

        if (chatService.isBusy()) {
            player.sendSystemMessage(Component.literal(
                    "[Genesis] AI 正在处理上一条请求。"
            ).withStyle(ChatFormatting.YELLOW));

            return 0;
        }

        if (message.isBlank() || message.length() > 600) {
            source.sendFailure(Component.literal(
                    "消息不能为空，且不能超过600个字符。"
            ));

            return 0;
        }

        player.sendSystemMessage(Component.literal(
                "[Genesis] 正在思考..."
        ).withStyle(ChatFormatting.YELLOW));

        try {
            chatService.ask(playerId, message)

                    .whenComplete((reply, error) -> {

                        server.execute(() -> {

                            // 防止已经关闭的世界收到旧回复
                            if (SERVICES.get(server)
                                    != chatService) {
                                return;
                            }

                            chatService.finish(
                                    playerId,
                                    message,
                                    error == null ? reply : null
                            );

                            ServerPlayer currentPlayer =
                                    server.getPlayerList()
                                            .getPlayer(playerId);

                            if (currentPlayer == null) {
                                return;
                            }

                            if (error != null) {
                                currentPlayer.sendSystemMessage(
                                        Component.literal(
                                                "[Genesis] AI 请求失败，"
                                                + "请检查 Ollama 服务及游戏日志。"
                                        ).withStyle(
                                                ChatFormatting.RED
                                        )
                                );

                                error.printStackTrace();
                                return;
                            }

                            currentPlayer.sendSystemMessage(
                                    Component.literal(
                                            "[Genesis] "
                                    ).withStyle(
                                            ChatFormatting.GREEN
                                    ).append(
                                            Component.literal(reply)
                                                    .withStyle(
                                                            ChatFormatting.WHITE
                                                    )
                                    )
                            );
                        });
                    });

        } catch (RuntimeException error) {
            source.sendFailure(Component.literal(
                    "[Genesis] 无法启动 AI 请求。"
            ));

            error.printStackTrace();
            return 0;
        }

        return 1;
    }

    private static int clear(
            CommandSourceStack source
    ) throws CommandSyntaxException {

        ServerPlayer player =
                source.getPlayerOrException();

        ChatService chatService =
                service(source.getServer());

        if (chatService.isBusy()) {
            source.sendFailure(Component.literal(
                    "请等待当前 AI 请求结束后再清除记忆。"
            ));

            return 0;
        }

        chatService.clear(player.getUUID());

        player.sendSystemMessage(Component.literal(
                "[Genesis] 对话记忆已清除。"
        ).withStyle(ChatFormatting.GREEN));

        return 1;
    }

    private static int status(
            CommandSourceStack source
    ) throws CommandSyntaxException {

        ServerPlayer player =
                source.getPlayerOrException();

        ChatService chatService =
                service(source.getServer());

        player.sendSystemMessage(Component.literal(
                "=== Genesis Status ==="
        ).withStyle(ChatFormatting.GOLD));

        player.sendSystemMessage(Component.literal(
                "Model: " + ChatService.MODEL
        ));

        player.sendSystemMessage(Component.literal(
                "State: "
                + (chatService.isBusy() ? "Busy" : "Idle")
        ));

        player.sendSystemMessage(Component.literal(
                "History messages: "
                + chatService.historySize(player.getUUID())
        ));

        return 1;
    }

    public static void onServerStopping(
            ServerStoppingEvent event
    ) {
        SERVICES.remove(event.getServer());
    }
}
