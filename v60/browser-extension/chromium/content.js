// Replaces emoji pictures (<img alt="😀">, <span class="emoji" style="background-image:…">) with the
// style chosen in EmojiKey. Swaps happen before the page is painted, so the site's own emoji never show.
// v1.5: Discord's message box and emoji picker draw emoji as <img alt=":relaxed:" data-name=":relaxed:">
// (a shortcode, no emoji character). Those are now resolved back to emoji and replaced too.
(() => {
  const api = typeof browser !== "undefined" ? browser : chrome;
  console.log("[EmojiKey] extension loaded on " + location.hostname);
  const EMOJI = /\p{Extended_Pictographic}|\p{Regional_Indicator}|⃣/u;
  const BG_SEL = '.emoji[style*="/emoji/"], [data-plain-text]:not(img)';
  const OLD = 'img.emoji, img[data-plain-text]';

  // Until an emoji has its new picture, hide the site's picture (no flash of the old style).
  // If EmojiKey does not answer, data-ek-fail brings the site's picture back.
  // While a picture is still being found the emoji stays invisible (never the black text glyph).
  const css = document.createElement("style");
  // An emoji whose picture is not ready within LATE_MS is shown with the site's own picture (data-ek-late)
  // and swapped as soon as the right one arrives: a short wait is invisible, a long gap never happens.
  const LATE_MS = 120;
  // Inside the message box (contenteditable) nothing is ever hidden: a gap there is worse than the old picture.
  const pend = ":not([data-ek-ok]):not([data-ek-fail]):not([data-ek-late]):not([contenteditable] *)";
  css.textContent =
    `${BG_SEL.split(",").map((s) => s.trim() + pend).join(",")}{background-image:none!important}` +
    `img.emoji${pend},img[data-plain-text]${pend}{visibility:hidden!important}`;
  (document.head || document.documentElement).appendChild(css);

  const seen = new Set();
  const counts = {};
  function report(msg, kind) {
    kind = kind || "info";
    counts[kind] = (counts[kind] || 0) + 1;
    if (counts[kind] <= (kind === "html" ? 3 : 25) && !seen.has(msg)) {
      seen.add(msg);
      console.log("[EmojiKey] " + msg);
    }
  }

  // Discord shortcodes -> emoji. Discord's message box and emoji picker draw emoji as
  // <img class="emoji" alt=":relaxed:" data-name=":relaxed:" src="/assets/<hash>.svg">:
  // no emoji character anywhere, so the emoji has to be found from the shortcode.
  const SHORT = {};
  function add(names, e) {
    for (const n of names.split(" ")) if (n && !SHORT[n]) SHORT[n] = e;
  }
  // Smileys & emotion
  add("grinning","😀"); add("smiley","😃"); add("smile","🙂"); add("grin","😁");
  add("laughing","😆"); add("sweat_smile","😅"); add("joy","😂"); add("rofl","🤣");
  add("relaxed","☺️"); add("blush","😊"); add("innocent","😇"); add("slight_smile smiley2","🙂");
  add("upside_down upside_down_face","🙃"); add("wink","😉"); add("relieved","😌"); add("heart_eyes","😍");
  add("smiling_face_with_3_hearts","🥰"); add("kissing_heart","😘"); add("kissing","😗");
  add("kissing_smiling_eyes","😙"); add("kissing_closed_eyes","😚"); add("yum","😋");
  add("stuck_out_tongue","😛"); add("stuck_out_tongue_closed_eyes","😝");
  add("stuck_out_tongue_winking_eye","😜"); add("zany_face zany","🤪"); add("raised_eyebrow eyebrow","🤨");
  add("monocle","🧐"); add("nerd nerd_face","🤓"); add("sunglasses cool","😎"); add("star_struck","🤩");
  add("smirk","😏"); add("unamused","😒"); add("disappointed","😞"); add("pensive","😔");
  add("confused","😕"); add("worried","😟"); add("slight_frown slightly_frowning_face","🙁"); add("frowning2 white_frowning_face","☹️");
  add("persevere","😣"); add("confounded","😖"); add("tired_face","😫"); add("weary","😩");
  add("pleading_face","🥺"); add("cry","😢"); add("sob","😭"); add("scream","😱");
  add("flushed","😳"); add("dizzy_face","😵"); add("rage","😡"); add("angry","😠");
  add("face_with_symbols_over_mouth cursing_face","🤬"); add("exploding_head mind_blown","🤯"); add("grimacing","😬");
  add("cold_face freezing","🥶"); add("hot_face overheat","🥵"); add("party_face","🥳"); add("sneezing_face sneeze","🤧");
  add("vomiting face_vomiting","🤮"); add("mask","😷"); add("face_with_thermometer","🤒"); add("face_with_head_bandage","🤕");
  add("sleeping","😴"); add("zzz","💤"); add("poop hankey poopface","💩"); add("ghost","👻");
  add("skull skull_and_crossbones","💀"); add("alien","👽"); add("space_invader","👾"); add("robot robot_face","🤖");
  add("jack_o_lantern","🎃"); add("smiley_cat","😺"); add("smile_cat","😸"); add("joy_cat","😹");
  add("heart_eyes_cat","😻"); add("smirk_cat","😼"); add("kissing_cat","😽"); add("scream_cat","🙀");
  add("crying_cat_face","😿"); add("pouting_cat","😾");
  add("heart hearts","❤️"); add("broken_heart","💔"); add("cupid","💘"); add("gift_heart","💝");
  add("sparkling_heart","💖"); add("two_hearts","💕"); add("revolving_hearts","💞"); add("heartbeat","💓");
  add("heartpulse beating_heart","💗"); add("blue_heart","💙"); add("green_heart","💚"); add("yellow_heart","💛");
  add("purple_heart","💜"); add("black_heart","🖤"); add("orange_heart","🧡"); add("brown_heart","🤎"); add("white_heart","🤍");
  add("triumph","😤"); add("open_mouth","😮"); add("hushed","😯"); add("cold_sweat","😰");
  add("astonished","😲"); add("sleepy","😪"); add("drooling_face drool","🤤"); add("thinking thinking_face","🤔");
  add("face_with_monocle","🧐"); add("shushing_face shush","🤫"); add("face_with_hand_over_mouth","🤭");
  add("lying_face liar","🤥"); add("neutral_face expressionless","😑"); add("no_mouth","😶"); add("rolling_eyes","🙄");
  add("hugging hugging_face","🤗"); add("handshake shaking_hands","🤝"); add("melting_face melting","🫠");
  // People & body
  add("wave hello hi","👋"); add("raised_hand","✋"); add("open_hands","👐"); add("raised_back_of_hand","🤚");
  add("handshake","🤝"); add("call_me_hand","🤙"); add("left_facing_fist","🤛"); add("right_facing_fist","🤜");
  add("fist fist_bump","✊"); add("punch facepunch","👊"); add("left_facing_fist","🤛"); add("pinched_fingers","🤏");
  add("v","✌️"); add("love_you love_you_gesture","🤟"); add("metal horns","🤘"); add("ok ok_hand","👌");
  add("pinching_hand pinched","🤏"); add("point_left","👈"); add("point_right","👉"); add("point_up_2","👆");
  add("point_down","👇"); add("point_up","☝️"); add("raised_hand_with_fingers_splayed hand_splayed","🖐️");
  add("hand_over_mouth","🤭"); add("eyes eyes2","👀"); add("eye","👁️"); add("brain brain_face","🧠");
  add("tooth","🦷"); add("bone","🦴"); add("baby","👶"); add("girl child","👧"); add("boy","👦");
  add("woman female_woman","👩"); add("man male_man","👨"); add("older_person older_adult","🧓"); add("older_woman grandma","👵");
  add("older_man grandpa","👴"); add("person_frowning","🙍"); add("person_pouting","🙎"); add("no_good no_good_sign","🙅");
  add("ok_woman","🙆"); add("raising_hand","🙋"); add("bow bowing_person","🙇"); add("face_palm facepalm","🤦");
  add("shrug tshrug","🤷"); add("woman_health_worker doctor_woman","👩‍⚕️"); add("man_health_worker doctor","👨‍⚕️");
  add("woman_student student_woman","👩‍🎓"); add("man_student student","👨‍🎓"); add("cop police_officer","👮");
  add("detective spy","🕵️"); add("construction_worker worker","👷"); add("princess","👸"); add("prince","🤴");
  add("bride_with_veil person_with_veil","👰"); add("pregnant_woman expecting","🤰"); add("santa mrs_claus","🎅");
  add("superhero","🦸"); add("supervillain villain","🦹"); add("mage wizard","🧙"); add("fairy","🧚");
  add("vampire vampire_face","🧛"); add("mermaid merperson","🧜"); add("elf","🧝"); add("genie","🧞"); add("zombie","🧟");
  add("walking person_walking","🚶"); add("runner running","🏃"); add("dancer woman_dancing","💃");
  add("man_dancing male_dancer","🕺"); add("haircut person_getting_haircut","💇"); add("massage person_getting_massage","💆");
  add("clap","👏"); add("raised_hands praise","🙌"); add("folded_hands pray","🙏"); add("nail_care nail_polish","💅");
  add("selfie","🤳"); add("muscle strong","💪"); add("mechanical_arm robot_arm","🦾"); add("mechanical_leg robot_leg","🦿");
  add("leg","🦵"); add("foot","🦶"); add("ear","👂"); add("nose","👃");
  add("writing_hand","✍️"); add("handshake","🤝"); add("ear_with_hearing_aid","🦻"); add("nose_tissue","🤧");
  // Animals & nature
  add("monkey_face","🐵"); add("monkey","🐒"); add("gorilla","🦍"); add("orangutan","🦧"); add("dog dog2 doggo","🐶");
  add("pug","🐶"); add("dog2 dog_face","🐕"); add("guide_dog","🦮"); add("service_dog","🐕‍🦺"); add("cat cat2","🐱");
  add("cat2","🐈"); add("black_cat","🐈‍⬛"); add("lion lion_face","🦁"); add("tiger tiger_face","🐯");
  add("leopard","🐆"); add("horse horse_face","🐴"); add("racehorse","🐎"); add("unicorn unicorn_face","🦄");
  add("zebra","🦓"); add("deer","🦌"); add("cow cow_face","🐮"); add("ox water_buffalo","🐃");
  add("cow2","🐄"); add("pig pig_face","🐷"); add("pig2","🐖"); add("boar","🐗"); add("pig_nose","🐽");
  add("ram","🐏"); add("sheep sheep_face","🐑"); add("goat","🐐"); add("dromedary_camel camel","🐪");
  add("camel","🐫"); add("llama alpaca","🦙"); add("giraffe","🦒"); add("elephant","🐘"); add("rhinoceros rhino","🦏");
  add("hippopotamus hippo","🦛"); add("mouse mouse_face","🐭"); add("mouse2","🐁"); add("rat","🐀");
  add("hamster hamster_face","🐹"); add("rabbit rabbit_face","🐰"); add("rabbit2","🐇"); add("chipmunk","🐿️");
  add("fox fox_face","🦊"); add("raccoon","🦝"); add("bear bear_face","🐻"); add("panda_face panda","🐼");
  add("koala koala_face","🐨"); add("teddy_bear","🧸"); add("skunk skunk_face","🦨"); add("sloth sloth_face","🦥");
  add("otter otter_face","🦦"); add("kangaroo","🦘"); add("badger","🦡"); add("bat bat2","🦇");
  add("feet paw_prints","🐾"); add("turkey turkey_face","🦃"); add("chicken","🐔"); add("rooster","🐓");
  add("hatched_chick baby_chick","🐤"); add("hatching_chick","🐣"); add("baby_chick","🐥"); add("bird bird2","🐦");
  add("penguin","🐧"); add("dove dove_face","🕊️"); add("eagle eagle_face","🦅"); add("duck duck_face","🦆");
  add("swan swan_face","🦢"); add("owl owl_face","🦉"); add("dodo","🦤"); add("flamingo flamingo_face","🦩");
  add("peacock peacock_face","🦚"); add("parrot parrot_face","🦜"); add("frog","🐸"); add("crocodile","🐊");
  add("turtle turtle_face","🐢"); add("lizard","🦎"); add("snake","🐍"); add("dragon_face dragon2","🐲");
  add("dragon","🐉"); add("sauropod","🦕"); add("trex t_rex","🦖"); add("whale whale2","🐳");
  add("whale2 whale_face","🐋"); add("dolphin","🐬"); add("fish fish_face","🐟"); add("tropical_fish","🐠");
  add("blowfish","🐡"); add("shark","🦈"); add("octopus octo","🐙"); add("crab crab_face","🦀");
  add("lobster","🦞"); add("shrimp","🦐"); add("squid","🦑"); add("snail","🐌"); add("butterfly","🦋");
  add("bug bug2","🐛"); add("bee honeybee","🐝"); add("ant","🐜"); add("fly","🪰"); add("beetle","🪲");
  add("cricket","🦗"); add("cockroach roach","🪳"); add("spider","🕷️"); add("spider_web web","🕸️");
  add("scorpion","🦂"); add("mosquito","🦟"); add("microbe germ virus","🦠"); add("blossom flower","🌸");
  add("cherry_blossom sakura","🌸"); add("rose","🌹"); add("wilted_rose wilted","🥀"); add("hibiscus","🌺");
  add("sunflower","🌻"); add("tulip","🌷"); add("bouquet","💐"); add("mushroom","🍄"); add("cactus","🌵");
  add("palm_tree palm","🌴"); add("evergreen_tree pine","🌲"); add("deciduous_tree tree","🌳"); add("seedling","🌱");
  add("herb","🌿"); add("four_leaf_clover clover","🍀"); add("bamboo","🎍"); add("maple_leaf","🍁");
  add("fallen_leaf leaves","🍂"); add("leaves leaf_fluttering","🍃"); add("earth_africa globe","🌍");
  add("earth_americas","🌎"); add("earth_asia","🌏"); add("full_moon","🌕"); add("moon crescent_moon","🌙");
  add("new_moon","🌑"); add("sun_with_face","🌞"); add("star stars2","⭐"); add("star2 glowing_star","🌟");
  add("sparkles","✨"); add("zap lightning","⚡"); add("fire flame lit","🔥"); add("cloud","☁️");
  add("partly_sunny","⛅"); add("rain cloud_rain","🌧️"); add("snowflake snow","❄️"); add("snowman","⛄");
  add("rainbow","🌈"); add("ocean waves","🌊"); add("volcano","🌋"); add("tornado","🌪️"); add("sunny sun2","☀️");
  // Food & drink
  add("green_apple apple","🍏"); add("apple","🍎"); add("pear","🍐"); add("tangerine orange","🍊");
  add("lemon","🍋"); add("banana","🍌"); add("watermelon melon","🍉"); add("grapes","🍇");
  add("strawberry berry","🍓"); add("blueberries blueberry","🫐"); add("cherries cherry","🍒");
  add("peach","🍑"); add("mango","🥭"); add("pineapple","🍍"); add("coconut","🥥"); add("kiwi kiwifruit","🥝");
  add("tomato","🍅"); add("eggplant aubergine","🍆"); add("avocado","🥑"); add("green_vegetables","🥬");
  add("broccoli","🥦"); add("leafy_green","🥬"); add("cucumber","🥒"); add("hot_pepper pepper spicy","🌶️");
  add("corn","🌽"); add("carrot","🥕"); add("onion","🧅"); add("garlic","🧄"); add("potato","🥔");
  add("croissant","🥐"); add("baguette_bread","🥖"); add("bread toast","🍞"); add("bagel","🥯");
  add("pretzel","🥨"); add("cheese cheese_wedge","🧀"); add("egg","🥚"); add("cooking","🍳");
  add("pancakes","🥞"); add("waffle","🧇"); add("bacon","🥓"); add("steak","🥩"); add("poultry_leg chicken_leg","🍗");
  add("chicken_meat meat","🍖"); add("hotdog hot_dog","🌭"); add("hamburger burger","🍔"); add("fries chips","🍟");
  add("pizza","🍕"); add("sandwich","🥪"); add("taco","🌮"); add("burrito","🌯"); add("stuffed_flatbread","🥙");
  add("falafel","🧆"); add("shallow_pan_of_food paella","🥘"); add("pot_of_food stew","🍲"); add("curry curry_rice","🍛");
  add("ramen noodles","🍜"); add("spaghetti pasta","🍝"); add("sweet_potato yam","🍠"); add("oden","🍢");
  add("sushi sushi1","🍣"); add("fried_shrimp shrimp_fried","🍤"); add("fish_cake","🍥"); add("dango","🍡");
  add("dumpling","🥟"); add("fortune_cookie","🥠"); add("takeout","🥡"); add("crab_rangoon rangoon","🦀");
  add("rice rice_ball","🍚"); add("rice_cracker","🍘"); add("bento","🍱"); add("popcorn","🍿");
  add("butter","🧈"); add("salt","🧂"); add("canned_food can","🥫"); add("icecream soft_serve","🍦");
  add("ice_cream","🍨"); add("shaved_ice","🍧"); add("donut doughnut","🍩"); add("cookie","🍪");
  add("birthday cake bday","🎂"); add("cake shortcake","🍰"); add("cupcake","🧁"); add("pie","🥧");
  add("chocolate_bar chocolate","🍫"); add("candy sweet","🍬"); add("lollipop lollypop","🍭");
  add("custard pudding dessert","🍮"); add("honey honey_pot","🍯"); add("baby_bottle","🍼"); add("milk_glass milk","🥛");
  add("coffee cafe","☕"); add("tea","🍵"); add("matcha","🍵"); add("mate","🧉"); add("sake","🍶");
  add("champagne bottle_pop","🍾"); add("wine wine_glass","🍷"); add("cocktail tropical_drink","🍹");
  add("tropical_drink","🍸"); add("beer beermug","🍺"); add("beers cheers","🍻"); add("clinking_glasses","🥂");
  add("tumbler glass whisky","🥃"); add("cup_with_straw juice","🥤"); add("beverage_box","🧃");
  add("mate","🧉"); add("ice_cube","🧊"); add("chopsticks","🥢"); add("plate_with_cutlery","🍽️");
  add("fork_and_knife fork_knife","🍴"); add("spoon","🥄"); add("bowl_with_spoon bowl_soup","🥣");

  // Activities & objects
  add("soccer football","⚽"); add("basketball","🏀"); add("football american_football","🏈");
  add("baseball","⚾"); add("softball","🥎"); add("tennis","🎾"); add("volleyball","🏐"); add("rugby","🏉");
  add("flying_disc frisbee","🥏"); add("8ball pool_8","🎱"); add("golf","⛳"); add("ping_pong table_tennis","🏓");
  add("badminton","🏸"); add("boxing_glove boxing","🥊"); add("martial_arts_uniform karate","🥋");
  add("goal_net","🥅"); add("ice_skate skating","⛸️"); add("fishing_pole fish fishing","🎣");
  add("diving_mask snorkel","🤿"); add("running_shirt","🎽"); add("ski skis","🎿"); add("sled","🛷");
  add("curling_stone curling","🥌"); add("dart bulls_eye","🎯"); add("yo_yo yoyo","🪀"); add("kite","🪁");
  add("pool_8","🎱"); add("crystal_ball","🔮"); add("nazar_amulet nazar","🧿"); add("video_game game","🎮");
  add("joystick","🕹️"); add("slot_machine casino","🎰"); add("game_die dice","🎲"); add("jigsaw puzzle","🧩");
  add("teddy_bear","🧸"); add("spades black_spade","♠️"); add("hearts black_heart_suit","♥️");
  add("diamonds","♦️"); add("clubs","♣️"); add("chess_pawn pawn","♟️"); add("mahjong","🀄");
  add("performing_arts theater","🎭"); add("art artist_paintbrush","🎨"); add("thread","🧵");
  add("sewing_needle needle","🪡"); add("yarn ball_of_yarn","🧶"); add("knot","🪢"); add("guitar","🎸");
  add("trumpet","🎺"); add("violin","🎻"); add("banjo","🪕"); add("drum drum_with_drumsticks","🥁");
  add("long_drum","🪘"); add("saxophone sax","🎷"); add("accordion","🪗"); add("flute","🪈"); add("clapper movie clapper","🎬");
  add("microphone mic","🎤"); add("headphones headphones2","🎧"); add("musical_score music_score","🎼");
  add("notes music music_notes","🎶"); add("musical_note music_note","🎵"); add("trophy cup trophy2","🏆");
  add("medal medal_military","🎖️"); add("first_place medal_gold 1st_place","🥇"); add("second_place medal_silver 2nd","🥈");
  add("third_place medal_bronze 3rd","🥉"); add("ticket tickets","🎫"); add("circus_tent","🎪"); add("party popper tada","🎉");
  add("confetti_ball","🎊"); add("balloon balloons","🎈"); add("christmas_tree xmas_tree","🎄");
  add("santa santa_claus","🎅"); add("mrs_claus christmas_woman","🤶"); add("mrs_claus","🎅"); add("fireworks","🎆");
  add("sparkler","🎇"); add("japanese_gifs japanese_dolls","🎎"); add("carp_streamer carp","🎏"); add("wind_chime chime","🎐");
  add("mochi moon_ceremony","🍡"); add("red_envelope envelope","🧧"); add("ribbon","🎀"); add("gift present","🎁");
  add("bowl_with_spoon","🥣"); add("amphora","🏺"); add("syringe","💉"); add("drop_of_blood blood","🩸");
  add("pill pills","💊"); add("adhesive_bandage bandage","🩹"); add("stethoscope","🩺"); add("dna","🧬");
  add("broom sweep","🧹"); add("basket","🧺"); add("soap","🧼"); add("bubbles sponge","🧽");
  add("fire_extinguisher extinguisher","🧯"); add("shopping_cart cart","🛒"); add("smoking cigarette","🚬");
  add("coffin casket","⚰️"); add("urn funeral","⚱️"); add("magic_wand wand","🪄"); add("pin pin2","📍");
  add("bell bells","🔔"); add("no_bell mute_bell","🔕"); add("alarm_clock clock","⏰"); add("watch wristwatch","⌚");
  add("hourglass","⏳"); add("hourglass_flowing_sand","⏳"); add("watch","⌚"); add("compass","🧭");
  add("bulb light_bulb idea","💡"); add("flashlight torch","🔦"); add("candle","🕯️"); add("fire_camp campfire","🔥");
  add("wastebasket trash","🗑️"); add("package parcel","📦"); add("mailbox mail","📫"); add("envelope letter","✉️");
  add("incoming_envelope","📨"); add("envelope_with_arrow","📩"); add("outbox","📤"); add("inbox_tray inbox","📥");
  add("lock locked","🔒"); add("unlock unlocked","🔓"); add("key keys","🔑"); add("old_key skeleton_key","🗝️");
  add("hammer tools","🔨"); add("wrench","🔧"); add("screwdriver","🪛"); add("nut_and_bolt bolt","🔩");
  add("gear cog","⚙️"); add("clamp compress","🗜️"); add("balance_scale scales","⚖️"); add("white_cane blind_cane","🦯");
  add("link chain","🔗"); add("chains","⛓️"); add("toolbox tool","🧰"); add("magnet","🧲");
  add("alembic","⚗️"); add("test_tube tube","🧪"); add("petri_dish petri","🧫"); add("dna dna_helix","🧬");
  add("microscope","🔬"); add("telescope","🔭"); add("satellite dish antenna","📡"); add("syringe shot","💉");
  add("pill meds","💊"); add("money moneybag money_bag","💰"); add("dollar cash","💵"); add("pound","💷");
  add("euro","💶"); add("yen","💴"); add("money_with_wings flying_money","💸"); add("credit_card card","💳");
  add("chart chart_with_upwards_trend graph","📈"); add("chart_with_downwards_trend","📉"); add("bar_chart","📊");
  add("currency_exchange exchange","💱"); add("heavy_dollar_sign","💲"); add("receipt","🧾"); add("coin","🪙");
  add("book books2","📖"); add("open_book book","📖"); add("books reading","📚"); add("notebook notebook_with_decorative_cover","📓");
  add("ledger","📒"); add("page_with_curl page","📄"); add("scroll","📜"); add("pencil2 pencil","✏️");
  add("pen ballpoint","🖊️"); add("paintbrush brush","🖌️"); add("fountain_pen","🖋️"); add("memo note","📝");
  add("bookmark bookmarks","🔖"); add("newspaper news","📰"); add("camera camera2 photo","📸"); add("video_camera camcorder","📹");
  add("movie_camera film","🎥"); add("projector","📽️"); add("tv television","📺"); add("radio radio2","📻");
  add("studio_microphone studio","🎙️"); add("level_slider","🎚️"); add("control_knobs","🎛️"); add("computer pc","🖥️");
  add("keyboard","⌨️"); add("printer","🖨️"); add("floppy_disk floppy save","💾"); add("minidisc","💽");
  add("cd","💿"); add("dvd","📀"); add("abacus","🧮"); add("mobile_phone phone iphone","📱");
  add("calling call","📲"); add("telephone phone2","☎️"); add("telephone_receiver receiver","📞");
  add("pager","📟"); add("fax","📠"); add("battery","🔋"); add("electric_plug plug","🔌");
  add("laptop","💻"); add("desktop_computer","🖥️"); add("computer_mouse mouse3","🖱️"); add("trackball","🖲️");
  add("joystick2","🕹️"); add("memory_card","🎴"); add("minidisc","💽"); add("smartwatch","⌚");
  add("flashlight","🔦"); add("bulb bulb2","💡"); add("compass2","🧭"); add("lock_with_ink_pen","🔏");
  // Travel, places & symbols
  add("car red_car","🚗"); add("taxi","🚕"); add("blue_car","🚙"); add("bus","🚌"); add("trolleybus","🚎");
  add("race_car formula1 f1","🏎️"); add("police_car","🚓"); add("ambulance","🚑"); add("fire_engine","🚒");
  add("minibus","🚐"); add("truck","🚚"); add("articulated_lorry","🚛"); add("tractor","🚜");
  add("motor_scooter scooter motorcycle moto","🛵"); add("bike bicycle pedal_bike","🚲"); add("motorway","🛣️");
  add("railway_track train","🛤️"); add("fuel_petrol gas","⛽"); add("rotating_light siren","🚨");
  add("traffic_light stoplight","🚦"); add("vertical_traffic_light","🚥"); add("construction roadwork","🚧");
  add("anchor boat_anchor","⚓"); add("sailboat boat sailing","⛵"); add("canoe kayak","🛶"); add("speedboat","🚤");
  add("ferry passenger_ship","⛴️"); add("motor_boat","🛥️"); add("ship titanic","🚢"); add("airplane plane","✈️");
  add("small_airplane small_plane","🛩️"); add("flight_departure","🛫"); add("flight_arrival","🛬");
  add("parachute","🪂"); add("seat sit","💺"); add("helicopter heli","🚁"); add("suspension_railway","🚟");
  add("mountain_cableway","🚠"); add("aerial_tramway","🚡"); add("artificial_satellite","🛰️");
  add("rocket ship launch","🚀"); add("bellhop_bell lobby_bell","🛎️"); add("luggage bags","🧳");
  add("hourglass_done","⌛"); add("cactus2","🌵"); add("mount_fuji fuji","🗻"); add("mountain_snow snow_mountain","🏔️");
  add("camping tent","⛺"); add("beach beach_umbrella","🏖️"); add("desert","🏜️"); add("desert_island island","🏝️");
  add("national_park park","🏞️"); add("stadium","🏟️"); add("classical_building building","🏛️");
  add("building_construction crane","🏗️"); add("bricks brick","🧱"); add("houses house","🏘️");
  add("derelict_house","🏚️"); add("house house_home home","🏠"); add("house_with_garden","🏡");
  add("office office_building","🏢"); add("post_office","🏣"); add("european_post_office","🏤");
  add("hospital","🏥"); add("bank","🏦"); add("hotel","🏨"); add("love_hotel","🏩"); add("convenience_store store","🏪");
  add("school","🏫"); add("department_store mall","🏬"); add("factory","🏭"); add("japanese_castle","🏯");
  add("castle european_castle","🏰"); add("wedding","💒"); add("tokyo_tower","🗼"); add("statue_of_liberty liberty_statue","🗽");
  add("church","⛪"); add("mosque","🕌"); add("synagogue","🕍"); add("shinto_shrine shrine","⛩️");
  add("kaaba","🕋"); add("fountain water_fountain","⛲"); add("tent","⛺"); add("foggy fog","🌫️");
  add("tokyo_tower","🗼"); add("night_with_stars stars","🌃"); add("sunrise_over_mountains sunrise","🌄");
  add("sunrise2","🌅"); add("city_sunset cityscape","🌆"); add("city_sunrise","🌇"); add("bridge_at_night bridge","🌉");
  add("hotsprings","♨️"); add("milky_way galaxy","🌌"); add("carousel_horse carousel","🎠");
  add("ferris_wheel","🎡"); add("roller_coaster coaster","🎢"); add("barber pole","💈"); add("circus_tent2","🎪");
  add("checkered_flag finish","🏁"); add("white_flag","🏳️"); add("black_flag","🏴"); add("pirate_flag jolly","🏴‍☠️");
  add("triangular_flag_on_post","🚩"); add("crossed_flags","🎌"); add("one one1 1️⃣","1️⃣");
  add("two two2 2️⃣","2️⃣"); add("three 3️⃣","3️⃣"); add("four 4️⃣","4️⃣"); add("five 5️⃣","5️⃣");
  add("six 6️⃣","6️⃣"); add("seven 7️⃣","7️⃣"); add("eight 8️⃣","8️⃣"); add("nine 9️⃣","9️⃣");
  add("zero 0️⃣","0️⃣"); add("keycap_ten 10","🔟"); add("hash #️⃣","#️⃣"); add("asterisk *️⃣","*️⃣");
  add("arrow_upper_right","↗️"); add("arrow_upper_left2","↖️"); add("arrow_lower_right","↘️"); add("arrow_lower_left","↙️");
  add("arrow_right","➡️"); add("arrow_left","⬅️"); add("arrow_up","⬆️"); add("arrow_down","⬇️");
  add("arrows_clockwise clock_wise","🔃"); add("arrows_counterclockwise rewind","🔄"); add("back","🔙");
  add("end","🔚"); add("on","🔛"); add("soon","🔜"); add("top","🔝"); add("place_of_worship worship","🛐");
  add("atom atom_symbol","⚛️"); add("om om_symbol","🕉️"); add("star_of_david david","✡️");
  add("wheel_of_dharma","☸️"); add("yin_yang yin","☯️"); add("latin_cross cross","✝️");
  add("orthodox_cross","☦️"); add("star_and_crescent crescent","☪️"); add("peace peace_symbol","☮️");
  add("menorah","🕎"); add("six_pointed_star dabir","🔯"); add("aries","♈"); add("taurus","♉");
  add("gemini","♊"); add("cancer","♋"); add("leo","♌"); add("virgo","♍"); add("libra","♎"); add("scorpius scorpio","♏");
  add("sagittarius sag","♐"); add("capricorn","♑"); add("aquarius","♒"); add("pisces","♓");
  add("ophiuchus","⛎"); add("twisted_rightwards_arrows shuffle","🔀"); add("repeat","🔁");
  add("repeat_one","🔂"); add("play arrow_forward","▶️"); add("pause pause_button","⏸️");
  add("stop_button stop2","⏹️"); add("record_button record","⏺️"); add("fast_forward","⏩"); add("rewind2","⏪");
  add("track_next next_track","⏭️"); add("track_previous prev_track","⏮️"); add("arrow_forward2","⏫"); add("arrow_backward","⏬");
  add("cinema","🎦"); add("low_brightness dim","🔅"); add("high_brightness bright","🔆");
  add("signal_strength signal bars","📶"); add("vibration_mode vibrate","📳"); add("mobile_phone_off phone_off","📴");
  add("female_sign female","♀️"); add("male_sign male","♂️"); add("medical_symbol health","⚕️");
  add("infinity","♾️"); add("recycle recycling","♻️"); add("fleur_de_lis fleur","⚜️"); add("trident trident_emblem","🔱");
  add("name_badge badge","📛"); add("beginner novice","🔰"); add("o button_o o2","⭕");
  add("white_check_mark check white_check","✅"); add("ballot_box ballot","☑️"); add("heavy_check_mark heavy_check","✔️");
  add("x cross red_x","❌"); add("negative_squared_cross_mark","❎"); add("curly_loop loop","➿");
  add("loop2","➰"); add("part_alternation_mark","〽️"); add("eight_spoked_asterisk asterisk","✳️");
  add("eight_pointed_black_star sparkle","✴️"); add("sparkle2","❇️"); add("copyright","©️");
  add("registered","®️"); add("tm trademark","™️"); add("# hash2","#️⃣"); add("interrobang","⁉️");
  add("question","❓"); add("grey_question","❔"); add("exclamation","❗"); add("grey_exclamation","❕");
  add("bangbang","‼️"); add("wavy_dash","〰️"); add("currency_exchange2","💱"); add("heavy_dollar_sign2","💲");
  add("loop3","〰️"); add("warning","⚠️"); add("children_crossing kids","🚸"); add("no_entry noentry","⛔");
  add("no_entry_sign forbidden","🚫"); add("no_pedestrians no_bicycles","🚷"); add("do_not_litter no_litter","🚯");
  add("non_potable_water no_water","🚱"); add("underage minor 18","🔞"); add("no_mobile_phones no_phone","📵");
  add("no_smoking no_cig","🚭"); add("heavy_minus_sign minus","➖"); add("heavy_plus_sign plus","➕");
  add("heavy_division_sign divide","➗"); add("heavy_multiplication_x multiply","✖️"); add("heavy_dollar","💲");
  add("infinity2","♾️"); add("white_circle","⚪"); add("black_circle","⚫"); add("red_circle red","🔴");
  add("blue_circle blue","🔵"); add("large_blue_circle","🔵"); add("small_red_triangle","🔺");
  add("small_red_triangle_down","🔻"); add("diamond_shape_with_a_inside diamond","🔶"); add("large_blue_diamond","🔷");
  add("small_orange_diamond orange_diamond","🔸"); add("small_blue_diamond blue_diamond","🔹");
  add("diamond2","💠"); add("grey_diamond diamond_grey","💠"); add("heart_exclamation exclam_heart","❣️");
  add("question2","❓"); add("heart2","❤️"); add("arrow_heading_up","⤴️"); add("arrow_heading_down","⤵️");
  add("asterisk_symbol","✳️"); add("keycap_asterisk","*️⃣");

  // How an emoji is resolved when the attribute holds only a shortcode (Discord message box & picker).
  const SHORT_RE = /^:[\w+\-]+:$/;
  function fromShortcode(v) {
    if (!v) return null;
    const t = v.trim();
    if (SHORT_RE.test(t)) return SHORT[t.slice(1, -1).toLowerCase()] || null;
    // "<:name:12345>" custom server emoji (or "a:name:123" animated): keep the site's own picture.
    if (/^<[an]?:[\w+\-]+:\d+>$/.test(t)) return null;
    return null;
  }

  const decoded = new Map(); // picture -> Image object kept so the browser has it decoded and cached
  function predecode(src) {
    if (!src || decoded.has(src)) return;
    const im = new Image();
    im.src = src;
    if (im.decode) im.decode().catch(() => {});
    decoded.set(src, im);
    if (decoded.size > 400) decoded.delete(decoded.keys().next().value);
  }

  const drawn = new Map();
  function windowsPicture(emoji) {
    if (drawn.has(emoji)) return drawn.get(emoji);
    let out = null;
    try {
      const c = document.createElement("canvas");
      c.width = c.height = 64;
      const g = c.getContext("2d");
      g.font = '50px "Segoe UI Emoji", "Segoe UI Symbol", sans-serif';
      g.textAlign = "center";
      g.textBaseline = "middle";
      g.fillText(emoji, 32, 35);
      out = c.toDataURL("image/png");
    } catch (e) {}
    drawn.set(emoji, out);
    return out;
  }

  // emoji -> picture (data URL) once known; null = EmojiKey has none (or is not running).
  // EmojiKey hands over ALL pictures of the chosen style once; they are kept in this site's IndexedDB
  // and loaded when the page starts, so no emoji ever waits for a request.
  const resolved = new Map();
  const pending = new Map();
  let failures = 0;
  let style = "";
  try {
    style = localStorage.getItem("emojikey-style") || "";
    document.documentElement.classList.toggle("ek-sys", style.startsWith("S"));
  } catch (e) {}

  // Hot cache: the emoji this site used most recently, kept in localStorage, which is read SYNCHRONOUSLY,
  // so they are swapped in the very first pass, before anything is painted (no waiting, no flash).
  const HOT_KEY = "emojikey-hot", HOT_MAX = 250, PNG = "data:image/png;base64,";
  const used = new Map(); // emoji -> base64 (without the data: prefix)
  try {
    const hot = JSON.parse(localStorage.getItem(HOT_KEY) || "null");
    if (hot && hot.style === style && hot.map) {
      for (const [k, v] of Object.entries(hot.map)) {
        used.set(k, v);
        resolved.set(k, PNG + v);
        if (k.includes("\uFE0F")) resolved.set(k.replace(/\uFE0F/g, ""), PNG + v);
      }
    }
  } catch (e) {}
  // On a site that has shown emoji, EVERY picture is kept in memory (read from IndexedDB right at page start),
  // so an emoji typed later is found at once, in the same instant it is inserted - no waiting, no gap.
  let warmed = false;
  function keep(k, v) {
    if (!v) return;
    resolved.set(k, v);
    if (k.includes("\uFE0F")) resolved.set(k.replace(/\uFE0F/g, ""), v);
  }
  function warmAll() {
    if (warmed) return;
    warmed = true;
    dbLoadAll().then(({ keys, vals }) => {
      keys.forEach((k, i) => keep(k, vals[i]));
      scan(document.documentElement);
    });
  }
  let siteMarked = false;
  let siteFlag = false; // this site has shown emoji before
  try {
    siteFlag = !!localStorage.getItem("emojikey-site");
    if (siteFlag) setTimeout(warmAll, 0);
  } catch (e) {}

  setTimeout(() => {
    let i = 0;
    for (const v of used.values()) setTimeout(() => predecode(PNG + v), 4 * i++);
  }, 0);

  let hotTimer = 0;
  function noteUse(emoji, src) {
    if (src && !siteMarked) {
      siteMarked = true;
      siteFlag = true;
      loadBulk(false);
      try {
        localStorage.setItem("emojikey-site", "1");
      } catch (e) {}
      warmAll();
    }
    if (!src || !src.startsWith(PNG) || used.has(emoji)) return;
    used.set(emoji, src.slice(PNG.length));
    if (hotTimer) return;
    hotTimer = setTimeout(() => {
      hotTimer = 0;
      try {
        while (used.size > HOT_MAX) used.delete(used.keys().next().value);
        localStorage.setItem(HOT_KEY, JSON.stringify({ style, map: Object.fromEntries(used) }));
      } catch (e) {}
    }, 1000);
  }

  let dbp = null;
  function db() {
    if (!dbp) {
      dbp = new Promise((resolve) => {
        try {
          const rq = indexedDB.open("emojikey", 1);
          rq.onupgradeneeded = () => rq.result.createObjectStore("pics");
          rq.onsuccess = () => resolve(rq.result);
          rq.onerror = () => resolve(null);
        } catch (e) {
          resolve(null);
        }
      });
    }
    return dbp;
  }
  async function dbPutMany(entries) {
    const d = await db();
    if (!d) return;
    // small transactions one after another: lookups can slip in between instead of waiting for all 3700 writes
    for (let i = 0; i < entries.length; i += 150) {
      await new Promise((resolve) => {
        try {
          const tx = d.transaction("pics", "readwrite");
          const st = tx.objectStore("pics");
          for (const [k, v] of entries.slice(i, i + 150)) st.put(v, k);
          tx.oncomplete = tx.onerror = tx.onabort = () => resolve();
        } catch (e) {
          resolve();
        }
      });
    }
  }
  async function dbClear() {
    const d = await db();
    if (!d) return;
    try {
      d.transaction("pics", "readwrite").objectStore("pics").clear();
    } catch (e) {}
  }
  async function dbGet(k) {
    const d = await db();
    if (!d) return null;
    return new Promise((resolve) => {
      try {
        const rq = d.transaction("pics", "readonly").objectStore("pics").get(k);
        rq.onsuccess = () => resolve(rq.result || null);
        rq.onerror = () => resolve(null);
      } catch (e) {
        resolve(null);
      }
    });
  }
  async function dbGetAny(emoji) {
    const d = await db();
    if (!d) return null;
    const bare = emoji.replace(/\uFE0F/g, "");
    const keys = [...new Set([emoji, bare, bare + "\uFE0F"])];
    return new Promise((resolve) => {
      try {
        const st = d.transaction("pics", "readonly").objectStore("pics");
        const res = [];
        let left = keys.length;
        const done = () => --left === 0 && resolve(res.find(Boolean) || null);
        keys.forEach((k, i) => {
          const rq = st.get(k);
          rq.onsuccess = () => {
            res[i] = rq.result;
            done();
          };
          rq.onerror = done;
        });
      } catch (e) {
        resolve(null);
      }
    });
  }
  async function dbCount() {
    const d = await db();
    if (!d) return 0;
    return new Promise((resolve) => {
      try {
        const rq = d.transaction("pics", "readonly").objectStore("pics").count();
        rq.onsuccess = () => resolve(rq.result || 0);
        rq.onerror = () => resolve(0);
      } catch (e) {
        resolve(0);
      }
    });
  }
  async function dbLoadAll() {
    const d = await db();
    if (!d) return { keys: [], vals: [] };
    return new Promise((resolve) => {
      try {
        const st = d.transaction("pics", "readonly").objectStore("pics");
        const keys = st.getAllKeys();
        const vals = st.getAll();
        vals.onsuccess = () => resolve({ keys: keys.result || [], vals: vals.result || [] });
        vals.onerror = () => resolve({ keys: [], vals: [] });
      } catch (e) {
        resolve({ keys: [], vals: [] });
      }
    });
  }

  function setStyle(v) {
    style = v;
    try {
      localStorage.setItem("emojikey-style", v);
    } catch (e) {}
    document.documentElement.classList.toggle("ek-sys", v.startsWith("S"));
  }
  // EmojiKey's style changed (iPhone <-> Android <-> Windows): forget old pictures and redo the page
  function noteStyle(v) {
    if (!v) return;
    if (style && style !== v) {
      resolved.clear();
      used.clear();
      try {
        localStorage.removeItem(HOT_KEY);
      } catch (e) {}
      dbClear();
      document.querySelectorAll("[data-ek-ok]").forEach((e) => delete e.dataset.ekOk);
      setStyle(v);
      if (siteFlag) loadBulk(true);
      scan(document.documentElement);
    }
    setStyle(v);
  }

  // EmojiKey hands over the pictures in small parts (300 at a time, the most used first). Each part is usable the
  // moment it arrives and is stored in this site's IndexedDB (browser storage, nothing to place anywhere).
  // Only sites that show emoji ask for them.
  let bulkRunning = false;
  const askPart = (from) =>
    new Promise((resolve) => {
      try {
        api.runtime.sendMessage({ part: true, from, n: 300, size: 48 }, (r) => {
          void (api.runtime && api.runtime.lastError);
          resolve(r || null);
        });
      } catch (e) {
        resolve(null);
      }
    });
  async function loadBulk(force) {
    if (bulkRunning) return;
    bulkRunning = true;
    try {
      const meta = Number(localStorage.getItem("emojikey-bulk-at") || 0);
      if (!force && (await dbCount()) > 800 && Date.now() - meta < 6 * 3600 * 1000) return;
      let from = 0,
        total = Infinity;
      while (from < total) {
        const r = await askPart(from);
        if (!r || !r.map) return;
        if (r.style && style && r.style !== style) return noteStyle(r.style); // style changed meanwhile: start over
        if (r.total) total = r.total;
        const entries = Object.entries(r.map);
        entries.forEach(([k, v]) => keep(k, v)); // usable at once
        scan(document.documentElement);
        await dbPutMany(entries);
        from += 300;
      }
      try {
        localStorage.setItem("emojikey-bulk-at", String(Date.now()));
      } catch (e) {}
    } catch (e) {
    } finally {
      bulkRunning = false;
    }
  }

  // First pass uses the hot cache (instant); everything else is looked up in IndexedDB or asked from EmojiKey
  scan(document.documentElement);
  api.runtime.sendMessage({ emoji: "\u{1F642}" }, (r) => {
    void (api.runtime && api.runtime.lastError);
    if (r && r.style) noteStyle(r.style);
    if (siteFlag) loadBulk(false);
  });

  // Typing: look at the message box right away (and again a moment later) instead of waiting for a timer
  function scanBox(t) {
    const box = t && t.closest && t.closest("[contenteditable]");
    if (!box) return;
    scan(box);
    requestAnimationFrame(() => scan(box));
    setTimeout(() => scan(box), 60);
    setTimeout(() => scan(box), 250);
  }
  for (const ev of ["input", "keyup", "paste"]) document.addEventListener(ev, (e) => scanBox(e.target), true);

  // Sites write the same emoji with or without the invisible variation selector (U+FE0F)
  function known(emoji) {
    if (resolved.get(emoji)) return emoji;
    const bare = emoji.replace(/\uFE0F/g, "");
    if (resolved.get(bare)) return bare;
    if ([...bare].length === 1 && resolved.get(bare + "\uFE0F")) return bare + "\uFE0F";
    return null;
  }

  function whenReady(emoji, cb) {
    const k = known(emoji);
    if (k) return cb(resolved.get(k), "memory"); // instant
    if (resolved.has(emoji) && resolved.get(emoji) === null) return cb(null, "none");
    let p = pending.get(emoji);
    if (!p) {
      // The stored picture and EmojiKey are asked AT THE SAME TIME; whichever has a picture first wins.
      const fromDb = dbGetAny(emoji).then((v) => (v ? { url: v, how: "db" } : null));
      const fromApp = new Promise((resolve) => {
        try {
          api.runtime.sendMessage({ emoji }, (r) => {
            void (api.runtime && api.runtime.lastError);
            resolve(r && r.url ? { ...r, how: "app" } : r || null);
          });
        } catch (e) {
          resolve(null);
        }
      });
      p = new Promise((resolve) => {
        let left = 2,
          app = null;
        fromDb.then((r) => (r ? resolve(r) : --left === 0 && resolve(app)));
        fromApp.then((r) => {
          app = r;
          if (r && r.url) resolve(r);
          else if (--left === 0) resolve(app);
        });
      }).then((r) => {
        pending.delete(emoji);
        if (r && r.style) noteStyle(r.style);
        const src = r && r.url === "text" ? windowsPicture(emoji) : r && r.url;
        if (src || ++failures > 3) resolved.set(emoji, src || null); // a few early failures are retried
        if (src && r.how === "app") dbPutMany([[emoji, src]]);
        return { src: src || null, how: (r && r.how) || "none" };
      });
      pending.set(emoji, p);
    }
    p.then((x) => cb(x.src, x.how));
  }

  // The emoji an element shows: alt / data attributes, its text, or the code point in its file name.
  // Discord's message box and picker put only a SHORTCODE in alt/data-name (":relaxed:"): fromShortcode() turns
  // it back into an emoji, so those pictures are replaced as well.
  function emojiOf(el) {
    for (const a of ["alt", "data-plain-text", "aria-label", "title", "data-emoji", "data-text", "data-name"]) {
      const v = el.getAttribute(a);
      if (v && EMOJI.test(v)) return v;
      const sc = fromShortcode(v);
      if (sc) return sc;
    }
    if (el.tagName !== "IMG") {
      const t = (el.textContent || "").trim();
      if (t && t.length <= 24 && EMOJI.test(t)) return t;
    }
    const m = /\/([0-9a-f]{4,6}(?:[-_][0-9a-f]{4,6})*)\.(?:png|svg|webp|gif)/i.exec(el.getAttribute("src") || "");
    if (m) {
      try {
        const s = String.fromCodePoint(...m[1].split(/[-_]/).map((h) => parseInt(h, 16)));
        if (EMOJI.test(s)) return s;
      } catch (e) {}
    }
    return null;
  }

  function swap(el) {
    const emoji = emojiOf(el);
    const isImg = el.tagName === "IMG";
    if (!emoji) {
      if (isImg && el.closest && el.closest("[contenteditable]")) report("unknown image in the message box: " + el.outerHTML.slice(0, 400));
      return;
    }
    if (emoji.length > 24 || /[A-Za-z]{2}/.test(emoji)) return;
    if (!isImg && !el.matches(BG_SEL)) return;
    // v1.7: sites (WhatsApp Web's chat list, for one) REUSE the same element for another emoji and only change
    // alt / data-plain-text, leaving src alone. Remember which emoji our picture belongs to; if it is no longer the
    // one the element shows, forget the old picture and look the new emoji up (never keep a picture of another emoji).
    if (el.dataset.ekEmoji && el.dataset.ekEmoji !== emoji) {
      delete el.dataset.ekOk;
      delete el.dataset.ekDone;
      delete el.dataset.ekWait;
      delete el.dataset.ekLate;
      delete el.dataset.ekFail;
      delete el.dataset.ekEmoji;
    }
    if (isImg && el.dataset.ekOk && el.dataset.ekDone === el.src) return;
    if (!isImg && el.dataset.ekOk && el.style.backgroundImage.startsWith('url("data:image/png')) return;
    if (!el.dataset.ekOk && !el.dataset.ekWait) {
      el.dataset.ekWait = "1";
      setTimeout(() => {
        if (!el.dataset.ekOk) el.dataset.ekLate = "1";
      }, LATE_MS);
    }
    const t0 = performance.now();
    whenReady(emoji, (src, how) => {
      if (emojiOf(el) !== emoji) return; // the element shows another emoji by now: that one has its own swap
      if (!src) {
        el.dataset.ekFail = "1";
        return report("no picture for " + emoji + " (EmojiKey not running, or no iPhone/Android/Windows chosen)");
      }
      delete el.dataset.ekFail;
      predecode(src);
      noteUse(emoji, src);
      if (isImg) {
        el.removeAttribute("srcset");
        el.style.setProperty("background-image", "none", "important");
        el.style.setProperty("object-fit", "contain", "important");
        el.src = src;
        el.dataset.ekDone = el.src;
      } else {
        el.style.setProperty("background-image", `url("${src}")`, "important");
        el.style.setProperty("background-size", "contain", "important");
        el.style.setProperty("background-position", "center", "important");
        el.style.setProperty("background-repeat", "no-repeat", "important");
      }
      el.dataset.ekOk = "1";
      el.dataset.ekEmoji = emoji;
      report("replacing emoji pictures");
      report(`${emoji} from ${how} in ${Math.round(performance.now() - t0)} ms`, "time");
    });
  }

  function scan(root) {
    if (root.nodeType !== 1) return;
    if (root.tagName === "IMG") swap(root);
    root.querySelectorAll && root.querySelectorAll("img, .emoji, [data-plain-text], [style*=\"/emoji/\"]").forEach(swap);
  }

  // Runs before the browser paints the change, so nothing old is ever visible
  // What does the site put in the message box when an emoji is typed, and when is it ready? (see the console)
  function inBox(n) {
    const el = n.nodeType === 1 ? n : n.parentElement;
    return !!(el && el.closest && el.closest("[contenteditable]"));
  }
  function trace(n) {
    if (n.nodeType === 3) {
      if (EMOJI.test(n.data) && inBox(n)) report("message box got an emoji as TEXT: " + n.data.slice(0, 12) + " (page draws it with the system font)", "composer");
      return;
    }
    if (n.nodeType !== 1 || !n.querySelectorAll) return;
    const imgs = n.tagName === "IMG" ? [n] : [...n.querySelectorAll("img")];
    for (const el of imgs) {
      if (!inBox(el)) continue;
      const e = emojiOf(el);
      if (!e) continue;
      for (const ms of [30, 400, 2000]) {
        setTimeout(() => {
          report(`message box ${e} after ${ms} ms: replaced=${!!el.dataset.ekOk} loaded=${el.complete && el.naturalWidth > 0} visibility=${getComputedStyle(el).visibility} inPage=${el.isConnected}`, "composer");
        }, ms);
      }
    }
  }

  new MutationObserver((list) => {
    for (const m of list) {
      if (m.type === "attributes") swap(m.target);
      else if (m.type === "characterData") trace(m.target);
      else
        m.addedNodes.forEach((n) => {
          scan(n);
          trace(n);
        });
    }
  }).observe(document.documentElement, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ["src", "alt", "data-plain-text", "aria-label", "data-name", "style"] });

  scan(document.documentElement);
  setInterval(() => scan(document.documentElement), 1500);
})();
