"""La version anglaise du devlog : chaque phrase de script.py, dans le meme
ordre. Les crochets servent a bien prononcer, comme la-bas."""

TITLES = [
    None, "MADE (ALMOST) ALL BY MYSELF", "A BIG OPTIMIZATION", "GRAPHICS MADE IN PYTHON", "A UNIQUE SOUND",
    "VARIED GAMEPLAY", "A FULL LEVEL EDITOR", "A PROJECT THAT KEEPS GROWING", None,
]

LINES = [
    "Hi everyone!",
    "Today, I want to show you a project that means a lot to me: Kitsu, my very own video game!",
    "Making a video game has been a dream of mine since I was a teenager. And today, I'm making it come true, little by little.",
    "Kitsu is a pixel art platformer where you play as a little fox who sets out on an adventure to recover a mysterious blue flame that was stolen from him.",
    "But behind this little fox, there is a huge amount of work: gameplay, graphics, music, effects, enemies, bosses, and even a level editor!",
    "In this video, I'll show you everything I've made so far, and take you behind the scenes of development.",

    "Kitsu is written in Rust, with the Bevy engine.",
    "I make a very large part of the project myself: the game mechanics, the enemies, the levels, the animations, the visual effects, the development tools, and much more.",
    "It's quite an ambitious project, and I'm always trying to improve the game, both on the technical side and in how it feels to play.",

    "Recently, I also did a big optimization pass on how Kitsu works.",
    "For example, I reworked the Bevy configuration to keep only the features the game really needs.",
    "Since Kitsu is a two D game, I don't need all the features meant for three D. So I turned off some of the ones I don't use, which makes the project's dependencies lighter.",
    "I also improved how images are handled.",
    "Some of the images used in the menus and screens can be quite large. Instead of keeping all their data in memory for nothing, I built a system that frees part of that data once it has been sent to the graphics side.",
    "And when the image is needed again, it can be reloaded.",
    "I also optimized how components are handled, so they are not modified when their value hasn't really changed. It may seem like a small detail, but it saves the engine some useless work.",
    "Finally, I made a diagnostic panel that lets me keep an eye on many things: the frame rate, the render time, the processor, the memory, the entities, and even the most expensive systems in the game.",
    "The goal is to spot problems more easily, and to keep improving performance.",

    "Another unusual thing about Kitsu is that I make my graphics with Python.",
    "I use scripts to create and generate the visual elements of the game: the sprites, the backgrounds, the animations, and some of the graphic effects.",
    "It lets me automate a lot of things, and keep a consistent look.",
    "I can also quickly change a few settings, and generate everything again without redoing it all by hand.",
    "I really enjoy working this way, because I can build Kitsu's visual identity in my own style.",

    "For the sounds, I use Python too.",
    "I want Kitsu to have a real sound identity, with recognizable sound effects and music of its own.",
    "A bit like in the Mario games, where some sounds are instantly recognizable, I'd love players to be able to recognize Kitsu just by hearing a few notes or a few sound effects.",
    "I'm also working on a dynamic music system. For example, the music can change with the situation: an extra layer of sound can come in when danger is near, or when the action heats up.",
    "And underwater, the sound is filtered, so you really feel immersed.",
    "The goal is for the sound to truly support the gameplay, and to be part of the atmosphere.",

    "On the gameplay side, Kitsu already has quite a few moves and mechanics.",
    "There's the dash, the wall jump, the slide, and the downward smash.",
    "But that's not all!",
    "You can also use different powers, like fire, lightning, wings, bubbles, and the star.",
    "And you can even turn into a giant wolf!",
    "I want each power to bring something different, and to open up new ways to move through the levels.",
    "There are also several types of enemies.",
    "For example, the bomber badger throws bombs, which you can pick up and throw right back.",
    "There's also a little mole that hides underground, before bursting out to chase Kitsu.",
    "And of course, there are several bosses, each with their own mechanics and their own challenges.",

    "One of the features I'm most proud of is the level editor, built right into the game.",
    "I didn't want to make just a small tool for placing a few blocks.",
    "I wanted to build a real editor, with different tools: brush, rectangle, fill, selection, and more.",
    "You can place blocks, enemies, mechanisms, secret doors, pipes, crates, pulleys, and many other things.",
    "You can also create hidden passages, fake walls, obstacles, and interactive elements.",
    "And best of all, you can test your level right from the editor.",
    "I also built a checking system, which makes sure that the items can be reached, and that the level can actually be finished.",
    "The idea, in the long run, is also to let players create their own levels, and share them with other people, thanks to a dedicated file format.",

    "Over the course of development, Kitsu has grown enormously.",
    "The game is planned to have around fifteen worlds, several bosses, lots of big coins to collect, secret passages, and even hidden levels.",
    "There's also a cosmetics shop, companions, lots of visual effects, and different environments, each with its own atmosphere.",
    "I've also worked on many effects: the weather, the particles, the lighting, the animations, and the camera effects.",
    "I really try to give each world its own personality, so that there is always something to discover.",

    "Of course, all of this is a huge amount of work.",
    "There are bugs, technical problems, features to start over, and sometimes things that don't work at all the way I planned.",
    "But that's what making a video game is all about.",
    "I'm really happy to see how far this project has come since I started.",
    "What began as a wish to make my own game has become a more and more ambitious project, into which I put a huge amount of time and passion.",
    "Kitsu is still in development, and there is a lot left to do. But I sincerely hope that one day, you will all be able to discover the game, and go on an adventure with this little fox.",
    "And if you really want to help me, add Kitsu to your wishlist on Steam, as soon as the page is online. For a small indie game, it changes everything!",
    "If you like the project, feel free to subscribe and follow its progress, because I plan to share news and behind the scenes videos regularly!",
    "Thanks for watching, and see you very soon!",
    "This is not just a game I'm developing. It's a dream I'm building, little by little.",
]

# Ce qui s'ecrit dans l'image.
WORDS = {
    "PIÈCE": "COIN", "SAUT": "JUMP", "RESSORT": "SPRING", "GROSSE PIÈCE": "BIG COIN",
    "LA MUSIQUE SEULE": "MUSIC ONLY", "UN DANGER : LES TAMBOURS": "DANGER: DRUMS", "SOUS L'EAU": "UNDERWATER",
    "DANS MA LISTE !": "WISHLISTED!", "+ LISTE DE SOUHAITS": "+ ADD TO WISHLIST",
    "BIENTÔT SUR STEAM": "COMING TO STEAM", "docs/cover.png": "steam-page/screenshots/01_kuro.png",
}
