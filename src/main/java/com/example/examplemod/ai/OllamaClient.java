
package com.example.examplemod.ai;

import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;

import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.time.Duration;
import java.util.List;
import java.util.concurrent.CompletableFuture;

public final class OllamaClient {

    private static final URI API_URL =
            URI.create("http://127.0.0.1:11434/api/chat");

    private final HttpClient client =
            HttpClient.newBuilder()
                    .connectTimeout(Duration.ofSeconds(5))
                    .build();

    public record Message(String role, String content) {}

    public CompletableFuture<String> chat(
            String model,
            List<Message> messages
    ) {
        JsonObject body = new JsonObject();

        body.addProperty("model", model);
        body.addProperty("stream", false);
        body.addProperty("keep_alive", "2m");

        if (model.startsWith("qwen3.5:")) {
            body.addProperty("think", false);
        }

        JsonArray messageArray = new JsonArray();

        for (Message message : messages) {
            JsonObject json = new JsonObject();

            json.addProperty("role", message.role());
            json.addProperty("content", message.content());

            messageArray.add(json);
        }

        body.add("messages", messageArray);

        JsonObject options = new JsonObject();

        options.addProperty("temperature", 0.3);
        options.addProperty("num_ctx", 4096);
        options.addProperty("num_predict", 256);

        body.add("options", options);

        HttpRequest request = HttpRequest.newBuilder()
                .uri(API_URL)
                .timeout(Duration.ofMinutes(3))
                .header("Content-Type", "application/json")
                .POST(HttpRequest.BodyPublishers.ofString(
                        body.toString()
                ))
                .build();

        return client.sendAsync(
                request,
                HttpResponse.BodyHandlers.ofString()
        ).thenApply(response -> {

            if (response.statusCode() != 200) {
                throw new IllegalStateException(
                        "Ollama HTTP error: "
                        + response.statusCode()
                        + " "
                        + response.body()
                );
            }

            JsonObject result =
                    JsonParser.parseString(response.body())
                            .getAsJsonObject();

            String reply = result
                    .getAsJsonObject("message")
                    .get("content")
                    .getAsString()
                    .strip();

            if (reply.isEmpty()) {
                throw new IllegalStateException(
                        "The AI returned an empty response."
                );
            }

            return reply;
        });
    }
}
