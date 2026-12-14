---
title: "Initial project summary: Project Ball"
date: 2026-12-14
groups: ProjectBall,software
---

Project Ball is an MMO tech-demo/test project for learning and implementing an MMO client/server architecture. I\'ve always been fascinated how MMO\'s are able to manage so many players simultaneously, and the networking/infrastructure requirements to do so. There\'s obviously countless resources that tell you to **not** make an MMO unless you have way too much money to throw at the development - but that obviously makes me want to try anyway.

In order to to take on this advice as best I can, I\'ve kept the scope as small as possible. As such, I wouldn\'t really call it a *game* as much as I would call it \"an over-engineered chat-room\". The point wasn\'t to make a \"fun game\", but to learn about the networking stack required to handle huge numbers of players. The MMO is essentially a big, open area where players can move around, and send chat messages.

I originally had planned to run SpacetimeDB as the back-end because it seems to handle essentially everything, and means I can focus on the front-end. It *is* open-source, but the project absolutely *reeks* of AI slop, with AI embedded in everything from the documentation, to the minimal working examples (must be a quality project if I need Claude for the *minimal working example*).

For this project, all the server stuff is being written in Rust, and game stuff uses the Godot engine, as well as Rust (thanks to [godot-rust](https://godot-rust.github.io/)).

## Networking Stack

The biggest issue with MMOs is scalability. The amount of work the server needs to do is $O(n^2)$ for the number of players - each client needs to receive updates from every[^1] other connected client.   Using more servers allows for more *total* clients, but the number of players present at a single moment in a single area is what contributes to the world feeling like it\'s alive and is one of the reasons people play MMO\'s.

[^1]: Not necessarily *every* other client, but selecting which other clients is part of the optimization.

Firstly, the choice of networking protocol. Games *love* using raw UDP sockets because they\'re significantly simpler and have lower overhead compared to TCP. The actual characteristics of the connection are so context dependent there is no way to describe it simply, but I believe UDP will always give the best **latency** (provided the packet *ever* arrives). My understanding, however, is that TCP is significantly better when you are managing *many* connections, each with small writes - exactly the situation for an MMO. 

For this project, I\'ve been using Web Sockets (secure), which does add a little more overhead to the TCP connection, but also allows for TLS. I had originally planned on building this as a WASM project, but the Websocket interface for my specific setup was broken.

The architecture is into 3 discrete server types:

 1. The root server (over HTTP/HTTPS)
 2. Authentication Server(s) (over WSS)
 3. World Server(s) (over WSS)

### Root Server

Because this is designed to be open-sourced, I was considering how I allow for people to host their own private servers. In order to ensure the connections to the server are secure, we require TLS on the socket - but if the server wants to use self-signed certificates there is no implicit trust from the client side. 

The root server is designed to accomplish two things:

 1. Route clients to both authentication and worlds server
 2. Provide a root CA, so client knows it can trust the peripheral servers.

Therefore, provided you trust the root server, your connections to the peripheral servers can be secure. It does not require the root server to have registered domain name with proper TLS certificates, and allows each peripheral server to have different TLS certificates, signed by a (potentially) self-signed CA.

![On startup you can select the root server](/assets/blog/init_ballmmo/root.png)

The routing is quite simple. At this stage I\'m only allowing a single authentication server from the root, as it ideally only has to interact with a player once before they move on to a world server. However, there can be many world servers, which the client can choose which one they want to connect to. The expectation is that worlds are disparate, characters in one world are not present in another.

### Authentication Server

This is quite simple, you connect to the server, tell it you either want to login or register, and the server either allows it or not. When you successfully login, you authentication server provides you with a signed JWT, identifying you to any of the world servers. This means that the world servers can trust you are who you say you are without explicitly needing to communicate with the authentication server.

![Root server routes the game to the authentication server to allow registration and logging in](/assets/blog/init_ballmmo/register.png)

### World Server

Once a world server has confirmed your identity using the JWT given, you can select an existing character, or create a new one. Once selected you begin to receive updates from the world server. Because you can only do 2 things, the server either updates your position, or sends a message. It spatially filters all other players, so you only receive updates from players a certain distance from you.

![In-game character creator](/assets/blog/init_ballmmo/character.png)

In the current implementation, the server *implicitly* trusts the position you send it, which on one hand means it doesn\'t need to do simulation to determine whether you can actually go where you say are, but on the other hand saturates the network connection. This is because every frame[^2] you are moving, you need to tell the server your new position - which takes up at least 8 bytes. If the server was doing the simulation, then we only need to tell the server what actions are being input, and when they change - but then we have to contend with desync. 

![New character in game](/assets/blog/init_ballmmo/game.png)

[^2]: The update is only sent on server ticks, but this is still 20Hz

## Benchmarks

I created a bot program, which effectively just logs into the game, creates a character and moves on arandom ellipse and runs completely headlessly. This means I can spin up a large number at once and benchmark the server. The server aims to run at 20Hz (so 50ms) so it needs to receive all client updates, send the correct packets back to each of them, and update the persistence database all in a single tick. Running 1000 headless clients, this uses about 12ms (~25% of the tick). I don\'t really know how good that is, but will continue to work on it.

The challenge is actually rendering all this in the game, as the client can receive a lot of updates in a single tick. This is because all these headless clients are continuously moving, therefore every server tick needs to update all of their positions, leaving the renderer to do a lot of work at once. I\'ll explore this more in-depth in a later post.

## Source Code

The source is all over the place at this stage, but I do plan to open-source it eventually.
