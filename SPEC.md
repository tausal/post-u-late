Hidden problem game: working spec
Dec 30, 2026 · @taulant
Each player builds a problem that the other must solve without seeing it first. The game crosses tower defense, competitive puzzle construction, autonomous agents and simultaneous hidden orders.
Design principle: every defeat should teach the player something. The biggest risk is a player who loses and has no idea what they could have done differently.
Vision
Core experience: launch a collection of objects into an unknown environment, and watch their inherent properties determine whether they succeed.
Long term: players design competing autonomous organizations.
The world: a mix of two things.
• An abstract geometric world, where shapes interact according to mathematical rules.
• A physical sandbox, where players can construct almost anything, including the attackers themselves.
How the two could fit (proposed): each basic shape stands for one building block, and its form shows what it does. Anything a player constructs can then be read by looking at it, and disguised by covering it.
Design so far
Budget
Both players get the same total, and it pays for both offense and defense. Neither knows how the other has split it.
Territory and defense
• Each player has their own territory, initially empty, with considerable freedom over its geometry.
• The parts are walls and obstacles, traps and environmental hazards, defensive units, decoys, resource generators, gates and conditional mechanisms, and a core that must be protected.
• Defenses behave as interconnected systems, not separate pieces.
• The builder can turn the opponent’s assumptions about the architecture into a weapon.
Example: a scout is deliberately allowed through a corridor. When it crosses a threshold, the entrance closes, another passage opens, and the attacking formation is split.
Attack
Decided: the first version uses purely property-driven objects. The engine is designed so that instructions can be added later.
Decided: the player sets the initial conditions, and each object’s properties determine everything after that. Precision and prediction matter more than dexterity, so there is no slingshot-style aiming.
• Each player secretly chooses units, entry positions, deployment timing and formation. Written behaviours, priorities and contingency plans come later, with instructions.
• Units are relatively stupid but highly specialized. Intelligence should emerge from their coordination.
• Later: units can carry conditional instructions, given before deployment.
• Later: instructions are written in a visual programming interface usable by people who have never programmed.
Information
• Preferred model: partial intelligence combined with active reconnaissance.
• Also considered: absolute blindness and persistent intelligence.
• What a player learns from an attack depends on what the surviving units gathered.
Building blocks (a direction under consideration)
Players get a small set of primitives, and everything else is constructed from them: matter, energy, movement, detection, communication, memory and conditional logic.
The counters below are Claude’s proposals. Each behaviour needs one, so that no construction is unbeatable.
Behaviour it opens up	Built from	Possible counter
Self-repairing defenses	Detection, matter, energy, logic, and a way to build (flag 11)	Cut the energy supply
Distributed intelligence	Communication, memory, logic	Break or jam the links
Emergent swarm behaviour	Movement, detection, communication	Lure the units others follow
Adaptive routing	Detection, memory, movement, logic	Show it false openings
Cascading system failures	Parts that share energy or signals	Isolate sections, at extra cost
Deceptive communication	Communication, memory	Check messages against what units detect
Competitive evolutionary strategies	Copying, variation and selection (flags 11 and 14)	Change the defense so old adaptations fail
How a round runs
1.  Both players build their defenses in secret.
2.  Both players assemble and instruct their attacking force in secret.
3.  Both attacks execute autonomously and simultaneously. Players watch and cannot intervene.
4.  Surviving units determine how much each player learns.
5.  Players modify their next attack, and potentially their defenses.
Where partial intelligence and reconnaissance fit in this order is still open (flag 7).
Known problems and first answers
The last column holds Claude’s notes on what each answer leaves unsettled.
Problem	First answer	Still to settle
Blind attacks feel like gambling	Units have local perception and make decisions on their own	The player also needs evidence to plan with before attacking (flag 7)
Players construct impenetrable bunkers	Require a traversable route, or make all walls destructible	Which one. Destructible walls alone reward raw firepower over solving (flag 4)
One strategy dominates	Interacting counters and resource trade-offs	Whether the counters hold up in automated matches (flag 13)
Watching becomes boring	Short simulations, cinematic replays and explainable failures	A target length for one simulation
Programming becomes intimidating	Behaviour presets, with optional advanced customization	Whether presets alone can win against custom designs (flag 12)
Players copy optimal layouts	Variable terrain and objectives	How this fits a territory that starts empty (flag 17)
Both players turtle indefinitely	Escalating offensive resources, or limited rounds	What wins the match. A round limit alone still lets both sides turtle (flag 16)
Flagged for review
The suggestions are Claude’s proposals, not decisions.
#	Question	Why it matters	Suggestion	Status
1	What does a player see of their own attack?	Watching all of it reveals everything, even if every unit dies, so survival stops mattering.	Watch your defense live. See your attack only through what survivors bring back.	Open
2	How much can a defense change between rounds?	A full rebuild makes intelligence worthless. No change makes the second attack too easy.	Allow limited, costly changes, so some intelligence goes stale.	Open
3	How is snowballing avoided?	Good attacks return more survivors, so more intelligence, so better attacks.	Failure teaches something too, such as where each unit was lost.	Open
4	What guarantees a fortress can be solved?	A player could seal the core behind maximum firepower.	Require a route. Generators supply the core along it, and the builder can disguise it. Walls can also break, but at a high cost.	Partly answered
5	How do the two attacks affect each other?	They could feel like two solo games side by side.	The shared budget for offense and defense links their choices. Reconnaissance should draw on it too.	Partly answered
6	How complex can instructions be?	Unlimited logic favours programmers and slows every round.	Wait until instructions are added. Then give each unit a few rule slots, and offer reusable squad templates.	Partly answered
7	What is revealed for free, and what must be scouted?	A bluff only works if the opponent has some evidence to misread.	Free facts are true but incomplete, such as where energy is used. Scouting costs budget.	Partly answered
8	How do units coordinate?	Simple units need a way to affect each other, or nothing emerges.	Communication is a building block. Make signals short-range, so killing the sender breaks the chain.	Partly answered
9	Do defenses use the same instructions as units?	Two systems would double what a newcomer must learn.	Use one “when this, do that” language for both.	Partly answered
10	Can players tell why something happened?	Unexplained surprises feel random, so nobody learns from them.	During a match, explain failures only from the player’s own units: which rule fired, and what it was waiting for. Reveal both sides in full after the match.	Partly answered
11	Is building or copying a building block?	Self-repair and evolution both need something that turns matter and energy into new parts.	Add construction as an eighth block, and make it slow and expensive.	Open
12	How do primitives stay easy for beginners?	Building everything from seven parts is harder than placing a ready-made wall or scout.	Start with ready-made parts that players can open, change and save as their own.	Partly answered
13	What stops one design from winning every time?	Open construction systems tend to be searched until a best build is found and copied.	Every block costs energy to run. Test balance with large numbers of automated matches.	Partly answered
14	Where does evolution happen?	Within a round, between rounds and across the player community are three different games.	Between rounds: surviving designs can be varied. Players still choose what to keep.	Open
15	Can enemies overhear or fake signals?	Deceptive communication needs a rule for who can hear a message and who can send one.	Anyone in range can hear. A unit can fake only a signal it has already heard and remembered.	Open
16	How does a player win the match?	The core must be protected, but nothing yet says what happens if both cores survive or both fall.	Play a fixed number of rounds and score only progress made in attack, so turtling cannot win.	Open
17	Does a territory start empty or with terrain?	Variable terrain discourages copied layouts, but it changes the original idea of an empty territory.	Both players get the same new terrain each match. It is fair, and it is shared knowledge to plan and bluff with.	Open
18	Can a player test what they should have done?	Knowing why an attack failed is not the same as knowing what would have worked.	After the match, let players change one thing and rerun the attack. The same inputs must always give the same result.	Open
19	Does the world run on physics or on exact rules?	Realistic physics makes results hard to predict, explain and repeat exactly, which reruns depend on (flag 18).	Use simple custom rules with exact arithmetic. Movement can then be smooth and still repeat exactly, so a grid is optional.	Open
20	What keeps constructed attackers simple and specialized?	If players can build anything, they can build one giant machine that does everything.	Make running costs rise faster than size, while every signal between units also costs energy.	Open
21	What makes it an organization and not an army?	The answer decides what the player designs: a list of orders, or a structure that acts without them.	Players design roles, who tells whom, and what happens when a member is lost. Any change it makes to itself follows rules the player wrote.	Open
22	Do objects follow instructions, or only their properties?	The core experience rests on inherent properties, but the attack design includes written instructions, priorities and contingency plans. This also affects flags 6, 9, 12 and 21.	Start with properties only, and design the engine to accept instructions later.	Decided
Engine principles (proposed)
Every object goes through the same three steps on every tick: sense, respond, act. In the first version, its properties fix the response. Later, an instruction part can supply the response instead, and nothing else in the engine changes.
• Objects are data. An object is a list of parts and property values. The engine has no special code for a “scout” or a “wall”.
• Parts talk through signals. A sensor sends a signal, and a motor receives one. An instruction part would later sit between them.
• Objects know only what they sense. None can read the whole map, so instructions cannot cheat later either.
• Everything costs energy. Moving, sensing and signalling draw on the same supply.
• Same inputs, same result. Any launch can be rerun exactly.
• Every event records its cause. The engine can then explain a defeat.
The instruction part itself should not be built yet. Wiring a sensor directly to a motor is enough to test that the slot for it works.
Technical stack (under consideration)
The notes are Claude’s.
Layer	Choice	Note
Simulation	Rust	One library, compiled for both the server and the browser
Local trajectory previews	WASM	Runs the same library, but only on what the player already knows
Server	Rust + Axum	Holds all hidden information and sends each player only what they may see
Async runtime	Tokio	Handles connections. The simulation runs on its own thread
Communication	WebSockets	Enough, because nobody gives input during a round
Frontend	React + TypeScript	Menus and building tools. The game view is drawn outside React
Rendering	Canvas 2D	Suits simple geometric shapes. Keep it separate so it can be replaced
LAN discovery	mDNS, with direct IP fallback	Done by the executable, because a browser page cannot do it
Distribution	Single executable with embedded frontend	One build per operating system
Three rules keep a launch exactly repeatable:
• Whole-number (fixed-point) arithmetic instead of floating point.
• A fixed time step and a stored random seed.
• Objects always processed in the same order.
The person hosting a match could inspect the hidden data on their own machine. That is acceptable between friends on a LAN, but not for ranked play.
Link to the research (proposed)
The game could serve as a test bed for a research question: under a fixed compute and energy budget, when does intelligence do better as one large unit, several independent ones, or a partly connected population?
• The fixed budget is already in the design.
• If signals cost energy, a player pays for every connection between units.
• Automated matches could compare the three arrangements across many defenses.
Results would describe this game’s rules. They could suggest a general claim, but not prove one.
First prototype (proposed)
A small playable version can test the core experience: one hidden environment, five object types and a launch button. Each object has four properties: weight, energy, sensing range, and what attracts or repels it.
It should answer two questions. Is a launch gripping to watch? After a failure, does the player know what to change?
What the first build contains
The first build, Blind launch, has one player, three hidden fields and five object types: ram, scout, seeker, follower and lure.
• Initial conditions: entry point, heading, speed and release time, set by exact values.
• Prediction: a dashed forecast uses only what earlier launches uncovered.
• Knowledge: in this build, everything an object senses is kept, even if the object is lost (flag 1).
• Repeatability: native Rust and WASM gave identical results on 1,000 test launches.
• Difficulty: in 12,000 random collections per field, 0.24%, 0.06% and 0.01% reached the core.
• Not built yet: the server, LAN play, the React interface and a second player.