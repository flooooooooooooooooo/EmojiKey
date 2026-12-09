// EmojiKey extra (v1.6) - companion for content.js, must run BEFORE it.
// Discord's message box and emoji picker draw emoji as <img> with only a SHORTCODE
// (alt=":relaxed:") and a hash-named file (/assets/646a62b7c6056b78.svg): no emoji character
// anywhere, so content.js cannot know which emoji it is. This script finds the emoji
// (shortcode table, computed flags/skin tones, or a hash learned from chat messages)
// and writes it into alt+title, which content.js then replaces like any other emoji.
(() => {
  const EMOJI = /\p{Extended_Pictographic}|\p{Regional_Indicator}|⃣/u;
  const SHORT = {};
  function add(names, e) {
    for (const n of names.split(" ")) SHORT[n] = e; // later add() wins: corrections below override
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
  add("shushing_face shush","🤫"); add("face_with_hand_over_mouth","🤭");
  add("lying_face liar","🤥"); add("neutral_face expressionless","😑"); add("no_mouth","😶"); add("rolling_eyes","🙄");
  add("hugging hugging_face","🤗"); add("handshake shaking_hands","🤝"); add("melting_face melting","🫠");
  // People & body
  add("wave hello hi","👋"); add("raised_hand","✋"); add("open_hands","👐"); add("raised_back_of_hand","🤚");
  add("call_me_hand","🤙"); add("left_facing_fist","🤛"); add("right_facing_fist","🤜");
  add("fist fist_bump","✊"); add("punch facepunch","👊"); add("pinched_fingers","🤏");
  add("v","✌️"); add("love_you love_you_gesture","🤟"); add("metal horns","🤘"); add("ok ok_hand","👌");
  add("point_left","👈"); add("point_right","👉"); add("point_up_2","👆");
  add("point_down","👇"); add("point_up","☝️"); add("raised_hand_with_fingers_splayed hand_splayed","🖐️");
  add("hand_over_mouth","🤭"); add("eyes eyes2","👀"); add("eye","👁️"); add("brain brain_face","🧠");
  add("tooth","🦷"); add("bone","🦴"); add("baby","👶"); add("girl child","👧"); add("boy","👦");
  add("woman female_woman","👩"); add("man male_man","👨"); add("older_person older_adult","🧓"); add("older_woman grandma","👵");
  add("older_man grandpa","👴"); add("person_frowning","🙍"); add("person_pouting","🙎"); add("no_good no_good_sign","🙅");
  add("ok_woman","🙆"); add("raising_hand","🙋"); add("bow bowing_person","🙇"); add("face_palm facepalm","🤦");
  add("shrug tshrug","🤷"); add("cop police_officer","👮"); add("detective spy","🕵️");
  add("construction_worker worker","👷"); add("princess","👸"); add("prince","🤴");
  add("bride_with_veil person_with_veil","👰"); add("pregnant_woman expecting","🤰"); add("santa mrs_claus","🎅");
  add("superhero","🦸"); add("supervillain villain","🦹"); add("mage wizard","🧙"); add("fairy","🧚");
  add("vampire vampire_face","🧛"); add("mermaid merperson","🧜"); add("elf","🧝"); add("genie","🧞"); add("zombie","🧟");
  add("walking person_walking","🚶"); add("runner running","🏃"); add("dancer woman_dancing","💃");
  add("man_dancing male_dancer","🕺"); add("haircut person_getting_haircut","💇"); add("massage person_getting_massage","💆");
  add("clap","👏"); add("raised_hands praise","🙌"); add("folded_hands pray","🙏"); add("nail_care nail_polish","💅");
  add("selfie","🤳"); add("muscle strong","💪"); add("mechanical_arm robot_arm","🦾"); add("mechanical_leg robot_leg","🦿");
  add("leg","🦵"); add("foot","🦶"); add("ear","👂"); add("nose","👃");
  add("writing_hand","✍️"); add("ear_with_hearing_aid","🦻"); add("nose_tissue","🤧");

  // Animals & nature
  add("monkey_face","🐵"); add("monkey","🐒"); add("gorilla","🦍"); add("orangutan","🦧"); add("dog dog2 doggo","🐶");
  add("pug","🐶"); add("guide_dog","🦮"); add("service_dog","🐕‍🦺"); add("cat cat2","🐱"); add("black_cat","🐈‍⬛");
  add("lion lion_face","🦁"); add("tiger tiger_face","🐯"); add("leopard","🐆"); add("horse horse_face","🐴");
  add("racehorse","🐎"); add("unicorn unicorn_face","🦄"); add("zebra","🦓"); add("deer","🦌");
  add("cow cow_face","🐮"); add("ox water_buffalo","🐃"); add("pig pig_face","🐷"); add("pig2","🐖");
  add("boar","🐗"); add("pig_nose","🐽"); add("ram","🐏"); add("sheep sheep_face","🐑"); add("goat","🐐");
  add("dromedary_camel camel","🐪"); add("camel","🐫"); add("llama alpaca","🦙"); add("giraffe giraffe_face","🦒");
  add("elephant elephant_face","🐘"); add("rhinoceros rhino","🦏"); add("hippopotamus hippo","🦛");
  add("mouse mouse_face","🐭"); add("mouse2","🐁"); add("rat","🐀"); add("hamster hamster_face","🐹");
  add("rabbit rabbit_face","🐰"); add("rabbit2","🐇"); add("chipmunk","🐿️"); add("fox fox_face","🦊");
  add("raccoon raccoon_face","🦝"); add("bear bear_face","🐻"); add("panda_face panda","🐼");
  add("koala koala_face","🐨"); add("teddy_bear","🧸"); add("skunk skunk_face","🦨"); add("sloth sloth_face","🦥");
  add("otter otter_face","🦦"); add("kangaroo kangaroo_face","🦘"); add("badger badger_face","🦡");
  add("bat bat2","🦇"); add("feet paw_prints","🐾"); add("turkey turkey_face","🦃"); add("chicken","🐔");
  add("rooster","🐓"); add("hatched_chick baby_chick","🐤"); add("hatching_chick","🐣"); add("baby_chick","🐥");
  add("bird bird2","🐦"); add("penguin","🐧"); add("dove dove_face","🕊️"); add("eagle eagle_face","🦅");
  add("duck duck_face","🦆"); add("swan swan_face","🦢"); add("owl owl_face","🦉"); add("dodo","🦤");
  add("flamingo flamingo_face","🦩"); add("peacock peacock_face","🦚"); add("parrot parrot_face","🦜");
  add("frog","🐸"); add("crocodile","🐊"); add("turtle turtle_face","🐢"); add("lizard","🦎");
  add("snake","🐍"); add("dragon_face dragon2","🐲"); add("dragon","🐉"); add("sauropod","🦕"); add("trex t_rex","🦖");
  add("whale whale2","🐳"); add("dolphin","🐬"); add("fish fish_face","🐟"); add("tropical_fish","🐠");
  add("blowfish","🐡"); add("shark shark_face","🦈"); add("octopus octo","🐙"); add("crab crab_face","🦀");
  add("lobster lobster_face","🦞"); add("shrimp","🦐"); add("squid","🦑"); add("snail","🐌");
  add("butterfly butterfly_face","🦋"); add("bug bug2","🐛"); add("bee honeybee","🐝"); add("ant","🐜");
  add("fly","🪰"); add("beetle","🪲"); add("cricket","🦗"); add("cockroach roach","🪳");
  add("spider","🕷️"); add("spider_web web","🕸️"); add("scorpion","🦂"); add("mosquito","🦟");
  add("microbe germ virus","🦠"); add("cherry_blossom sakura","🌸"); add("rose","🌹");
  add("wilted_rose wilted","🥀"); add("hibiscus","🌺"); add("sunflower","🌻"); add("tulip","🌷");
  add("bouquet","💐"); add("mushroom","🍄"); add("cactus","🌵"); add("palm_tree palm","🌴");
  add("evergreen_tree pine","🌲"); add("deciduous_tree tree","🌳"); add("seedling","🌱"); add("herb","🌿");
  add("four_leaf_clover clover","🍀"); add("bamboo","🎍"); add("maple_leaf","🍁"); add("fallen_leaf leaves","🍂");
  add("leaves leaf_fluttering","🍃"); add("earth_africa globe","🌍"); add("earth_americas","🌎"); add("earth_asia","🌏");
  add("new_moon","🌑"); add("full_moon","🌕"); add("crescent_moon moon","🌙"); add("sun_with_face","🌞");
  add("star stars2","⭐"); add("star2 glowing_star","🌟"); add("sparkles","✨"); add("zap lightning","⚡");
  add("fire flame lit","🔥"); add("cloud","☁️"); add("partly_sunny","⛅"); add("rain cloud_rain","🌧️");
  add("snowflake snow","❄️"); add("snowman","⛄"); add("rainbow","🌈"); add("ocean waves","🌊");
  add("volcano","🌋"); add("tornado","🌪️"); add("sunny sun2","☀️");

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
  add("pancakes","🥞"); add("waffle","🧇"); add("bacon","🥓"); add("steak","🥩");
  add("poultry_leg chicken_leg","🍗"); add("chicken_meat meat","🍖"); add("hotdog hot_dog","🌭");
  add("hamburger burger","🍔"); add("fries chips","🍟"); add("pizza","🍕"); add("sandwich","🥪");
  add("taco","🌮"); add("burrito","🌯"); add("stuffed_flatbread","🥙"); add("falafel","🧆");
  add("shallow_pan_of_food paella","🥘"); add("pot_of_food stew","🍲"); add("curry curry_rice","🍛");
  add("ramen noodles","🍜"); add("spaghetti pasta","🍝"); add("sweet_potato yam","🍠"); add("oden","🍢");
  add("sushi sushi1","🍣"); add("fried_shrimp","🍤"); add("fish_cake","🍥"); add("dango","🍡");
  add("dumpling","🥟"); add("fortune_cookie","🥠"); add("takeout","🥡"); add("rice rice_ball","🍚");
  add("rice_cracker","🍘"); add("bento","🍱"); add("popcorn","🍿"); add("butter","🧈"); add("salt","🧂");
  add("canned_food can","🥫"); add("icecream soft_serve","🍦"); add("ice_cream","🍨"); add("shaved_ice","🍧");
  add("donut doughnut","🍩"); add("cookie","🍪"); add("birthday cake bday","🎂"); add("cake shortcake","🍰");
  add("cupcake","🧁"); add("pie","🥧"); add("chocolate_bar chocolate","🍫"); add("candy sweet","🍬");
  add("lollipop lollypop","🍭"); add("custard pudding dessert","🍮"); add("honey honey_pot","🍯");
  add("baby_bottle","🍼"); add("milk_glass milk","🥛"); add("coffee cafe","☕"); add("tea","🍵");
  add("mate","🧉"); add("sake","🍶"); add("champagne bottle_pop","🍾"); add("wine wine_glass","🍷");
  add("cocktail tropical_drink","🍹"); add("beer beermug","🍺"); add("beers cheers","🍻");
  add("clinking_glasses","🥂"); add("tumbler glass whisky","🥃"); add("cup_with_straw juice","🥤");
  add("beverage_box","🧃"); add("ice_cube","🧊"); add("chopsticks","🥢"); add("plate_with_cutlery","🍽️");
  add("fork_and_knife fork_knife","🍴"); add("spoon","🥄"); add("bowl_with_spoon bowl_soup","🥣");
  // Activities, objects
  add("soccer football","⚽"); add("basketball","🏀"); add("football american_football","🏈");
  add("baseball","⚾"); add("softball","🥎"); add("tennis","🎾"); add("volleyball","🏐"); add("rugby","🏉");
  add("flying_disc frisbee","🥏"); add("8ball pool_8","🎱"); add("golf","⛳"); add("ping_pong table_tennis","🏓");
  add("badminton","🏸"); add("boxing_glove boxing","🥊"); add("martial_arts_uniform karate","🥋");
  add("goal_net","🥅"); add("ice_skate skating","⛸️"); add("fishing_pole fish fishing","🎣");
  add("diving_mask snorkel","🤿"); add("running_shirt","🎽"); add("ski skis","🎿"); add("sled","🛷");
  add("curling_stone curling","🥌"); add("dart bulls_eye","🎯"); add("yo_yo yoyo","🪀"); add("kite","🪁");
  add("crystal_ball","🔮"); add("nazar_amulet nazar","🧿"); add("video_game game","🎮");
  add("joystick","🕹️"); add("slot_machine casino","🎰"); add("game_die dice","🎲"); add("jigsaw puzzle","🧩");
  add("spades black_spade","♠️"); add("hearts black_heart_suit","♥️"); add("diamonds","♦️"); add("clubs","♣️");
  add("chess_pawn pawn","♟️"); add("mahjong","🀄"); add("performing_arts theater","🎭"); add("art artist_paintbrush","🎨");
  add("thread","🧵"); add("sewing_needle needle","🪡"); add("yarn ball_of_yarn","🧶"); add("knot","🪢");
  add("guitar","🎸"); add("trumpet","🎺"); add("violin","🎻"); add("banjo","🪕"); add("drum drum_with_drumsticks","🥁");
  add("long_drum","🪘"); add("saxophone sax","🎷"); add("accordion","🪗"); add("flute","🪈");
  add("clapper movie clapper","🎬"); add("microphone mic","🎤"); add("headphones headphones2","🎧");
  add("musical_score music_score","🎼"); add("notes music music_notes","🎶"); add("musical_note music_note","🎵");
  add("trophy cup trophy2","🏆"); add("medal medal_military","🎖️"); add("first_place medal_gold","🥇");
  add("second_place medal_silver","🥈"); add("third_place medal_bronze","🥉"); add("ticket tickets","🎫");
  add("circus_tent","🎪"); add("party popper tada","🎉"); add("confetti_ball","🎊"); add("balloon balloons","🎈");
  add("christmas_tree xmas_tree","🎄"); add("santa santa_claus","🎅"); add("mrs_claus christmas_woman","🤶");
  add("fireworks","🎆"); add("sparkler","🎇"); add("japanese_gifs japanese_dolls","🎎"); add("carp_streamer carp","🎏");
  add("wind_chime chime","🎐"); add("red_envelope envelope","🧧"); add("ribbon","🎀"); add("gift present","🎁");
  add("amphora","🏺"); add("syringe","💉"); add("drop_of_blood blood","🩸"); add("pill pills","💊");
  add("adhesive_bandage bandage","🩹"); add("stethoscope","🩺"); add("dna","🧬");
  add("broom sweep","🧹"); add("basket","🧺"); add("soap","🧼"); add("bubbles sponge","🧽");
  add("fire_extinguisher extinguisher","🧯"); add("shopping_cart cart","🛒"); add("smoking cigarette","🚬");
  add("coffin casket","⚰️"); add("urn funeral","⚱️"); add("magic_wand wand","🪄"); add("pin pin2","📍");
  add("bell bells","🔔"); add("no_bell mute_bell","🔕"); add("alarm_clock clock","⏰"); add("watch wristwatch","⌚");
  add("hourglass","⏳"); add("compass","🧭"); add("bulb light_bulb idea","💡"); add("flashlight torch","🔦");
  add("candle","🕯️"); add("wastebasket trash","🗑️"); add("package parcel","📦"); add("mailbox mail","📫");
  add("envelope letter","✉️"); add("incoming_envelope","📨"); add("envelope_with_arrow","📩");
  add("outbox","📤"); add("inbox_tray inbox","📥"); add("lock locked","🔒"); add("unlock unlocked","🔓");
  add("key keys","🔑"); add("old_key skeleton_key","🗝️"); add("hammer tools","🔨"); add("wrench","🔧");
  add("screwdriver","🪛"); add("nut_and_bolt bolt","🔩"); add("gear cog","⚙️"); add("clamp compress","🗜️");
  add("balance_scale scales","⚖️"); add("white_cane blind_cane","🦯"); add("link chain","🔗"); add("chains","⛓️");
  add("toolbox tool","🧰"); add("magnet","🧲"); add("alembic","⚗️"); add("test_tube tube","🧪");
  add("petri_dish petri","🧫"); add("microscope","🔬"); add("telescope","🔭"); add("satellite dish antenna","📡");
  add("money moneybag money_bag","💰"); add("dollar cash","💵"); add("pound","💷"); add("euro","💶"); add("yen","💴");
  add("money_with_wings flying_money","💸"); add("credit_card card","💳");
  add("chart chart_with_upwards_trend graph","📈"); add("chart_with_downwards_trend","📉"); add("bar_chart","📊");
  add("currency_exchange exchange","💱"); add("heavy_dollar_sign","💲"); add("receipt","🧾"); add("coin","🪙");
  add("book books2","📖"); add("open_book book","📖"); add("books reading","📚");
  add("notebook notebook_with_decorative_cover","📓"); add("ledger","📒"); add("page_with_curl page","📄");
  add("scroll","📜"); add("pencil2 pencil","✏️"); add("pen ballpoint","🖊️"); add("paintbrush brush","🖌️");
  add("fountain_pen","🖋️"); add("memo note","📝"); add("bookmark bookmarks","🔖"); add("newspaper news","📰");
  add("camera camera2 photo","📸"); add("video_camera camcorder","📹"); add("movie_camera film","🎥");
  add("projector","📽️"); add("tv television","📺"); add("radio radio2","📻"); add("studio_microphone studio","🎙️");
  add("level_slider","🎚️"); add("control_knobs","🎛️"); add("computer pc","🖥️"); add("keyboard","⌨️");
  add("printer","🖨️"); add("floppy_disk floppy save","💾"); add("minidisc","💽"); add("cd","💿"); add("dvd","📀");
  add("abacus","🧮"); add("mobile_phone phone iphone","📱"); add("calling call","📲"); add("telephone phone2","☎️");
  add("telephone_receiver receiver","📞"); add("pager","📟"); add("fax","📠"); add("battery","🔋");
  add("electric_plug plug","🔌"); add("laptop","💻"); add("desktop_computer","🖥️");
  add("computer_mouse mouse3","🖱️"); add("trackball","🖲️"); add("memory_card","🎴"); add("smartwatch","⌚");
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
  add("mountain_cableway","🚠"); add("aerial_tramway","🚡"); add("rocket ship launch","🚀");
  add("bellhop_bell lobby_bell","🛎️"); add("luggage bags","🧳"); add("mount_fuji fuji","🗻");
  add("mountain_snow snow_mountain","🏔️"); add("camping tent","⛺"); add("beach beach_umbrella","🏖️");
  add("desert","🏜️"); add("desert_island island","🏝️"); add("national_park park","🏞️"); add("stadium","🏟️");
  add("classical_building building","🏛️"); add("building_construction crane","🏗️"); add("bricks brick","🧱");
  add("houses house","🏘️"); add("derelict_house","🏚️"); add("house house_home home","🏠");
  add("house_with_garden","🏡"); add("office office_building","🏢"); add("post_office","🏣");
  add("european_post_office","🏤"); add("hospital","🏥"); add("bank","🏦"); add("hotel","🏨");
  add("love_hotel","🏩"); add("convenience_store store","🏪"); add("school","🏫");
  add("department_store mall","🏬"); add("factory","🏭"); add("japanese_castle","🏯");
  add("castle european_castle","🏰"); add("wedding","💒"); add("tokyo_tower","🗼");
  add("statue_of_liberty liberty_statue","🗽"); add("church","⛪"); add("mosque","🕌"); add("synagogue","🕍");
  add("shinto_shrine shrine","⛩️"); add("kaaba","🕋"); add("fountain water_fountain","⛲");
  add("foggy fog","🌫️"); add("night_with_stars stars","🌃"); add("sunrise_over_mountains sunrise","🌄");
  add("city_sunset cityscape","🌆"); add("city_sunrise","🌇"); add("bridge_at_night bridge","🌉");
  add("hotsprings","♨️"); add("milky_way galaxy","🌌"); add("carousel_horse carousel","🎠");
  add("ferris_wheel","🎡"); add("roller_coaster coaster","🎢"); add("barber pole","💈");
  add("checkered_flag finish","🏁"); add("white_flag","🏳️"); add("black_flag","🏴"); add("pirate_flag jolly","🏴‍☠️");
  add("triangular_flag_on_post","🚩"); add("crossed_flags","🎌");
  add("one one1","1️⃣"); add("two two2","2️⃣"); add("three","3️⃣"); add("four","4️⃣"); add("five","5️⃣");
  add("six","6️⃣"); add("seven","7️⃣"); add("eight","8️⃣"); add("nine","9️⃣"); add("zero","0️⃣");
  add("keycap_ten 10","🔟"); add("hash","*️⃣");
  add("arrow_upper_right","↗️"); add("arrow_upper_left2","↖️"); add("arrow_lower_right","↘️"); add("arrow_lower_left","↙️");
  add("arrow_right","➡️"); add("arrow_left","⬅️"); add("arrow_up","⬆️"); add("arrow_down","⬇️");
  add("arrows_clockwise clock_wise","🔃"); add("arrows_counterclockwise rewind","🔄"); add("back","🔙");
  add("end","🔚"); add("on","🔛"); add("soon","🔜"); add("top","🔝"); add("place_of_worship worship","🛐");
  add("atom atom_symbol","⚛️"); add("om om_symbol","🕉️"); add("star_of_david david","✡️");
  add("wheel_of_dharma","☸️"); add("yin_yang yin","☯️"); add("latin_cross cross","✝️");
  add("orthodox_cross","☦️"); add("star_and_crescent crescent","☪️"); add("peace peace_symbol","☮️");
  add("menorah","🕎"); add("six_pointed_star dabir","🔯"); add("aries","♈"); add("taurus","♉");
  add("gemini","♊"); add("cancer","♋"); add("leo","♌"); add("virgo","♍"); add("libra","♎");
  add("scorpius scorpio","♏"); add("sagittarius sag","♐"); add("capricorn","♑"); add("aquarius","♒"); add("pisces","♓");
  add("ophiuchus","⛎"); add("twisted_rightwards_arrows shuffle","🔀"); add("repeat","🔁");
  add("repeat_one","🔂"); add("play arrow_forward","▶️"); add("pause pause_button","⏸️");
  add("stop_button stop2","⏹️"); add("record_button record","⏺️"); add("fast_forward","⏩"); add("rewind2","⏪");
  add("track_next next_track","⏭️"); add("track_previous prev_track","⏮️");
  add("cinema","🎦"); add("low_brightness dim","🔅"); add("high_brightness bright","🔆");
  add("signal_strength signal bars","📶"); add("vibration_mode vibrate","📳"); add("mobile_phone_off phone_off","📴");
  add("female_sign female","♀️"); add("male_sign male","♂️"); add("medical_symbol health","⚕️");
  add("infinity","♾️"); add("recycle recycling","♻️"); add("fleur_de_lis fleur","⚜️"); add("trident trident_emblem","🔱");
  add("name_badge badge","📛"); add("beginner novice","🔰"); add("o button_o o2","⭕");
  add("white_check_mark check white_check","✅"); add("ballot_box ballot","☑️"); add("heavy_check_mark heavy_check","✔️");
  add("x cross red_x","❌"); add("negative_squared_cross_mark","❎"); add("curly_loop loop","➿");
  add("loop2","➰"); add("part_alternation_mark","〽️"); add("eight_spoked_asterisk asterisk","✳️");
  add("eight_pointed_black_star sparkle","✴️"); add("sparkle2","❇️"); add("copyright","©️");
  add("registered","®️"); add("tm trademark","™️"); add("interrobang","⁉️");
  add("question","❓"); add("grey_question","❔"); add("exclamation","❗"); add("grey_exclamation","❕");
  add("bangbang","‼️"); add("wavy_dash","〰️"); add("warning","⚠️"); add("children_crossing kids","🚸");
  add("no_entry noentry","⛔"); add("no_entry_sign forbidden","🚫"); add("no_pedestrians","🚷");
  add("do_not_litter no_litter","🚯"); add("non_potable_water no_water","🚱"); add("underage minor 18","🔞");
  add("no_mobile_phones no_phone","📵"); add("no_smoking no_cig","🚭");
  add("heavy_minus_sign minus","➖"); add("heavy_plus_sign plus","➕"); add("heavy_division_sign divide","➗");
  add("heavy_multiplication_x multiply","✖️"); add("white_circle","⚪"); add("black_circle","⚫");
  add("red_circle red","🔴"); add("blue_circle blue","🔵"); add("small_red_triangle","🔺");
  add("small_red_triangle_down","🔻"); add("diamond_shape_with_a_inside diamond","🔶"); add("large_blue_diamond","🔷");
  add("small_orange_diamond orange_diamond","🔸"); add("small_blue_diamond blue_diamond","🔹");
  add("diamond2","💠"); add("heart_exclamation exclam_heart","❣️"); add("arrow_heading_up","⤴️"); add("arrow_heading_down","⤵️");

  // Fixes for what the screenshot showed still in Discord's own style
  add("japanese_goblin goblin tengu","👺"); add("japanese_ogre ogre demon oni","👹");
  add("ghost","👻"); add("smiling_face_with_tear tear2","🥲"); add("money_face money_mouth","🤑");
  add("japanese_goblins","👺"); add("trollface troll","🧌"); add("saluting_face salute","🫡");
  add("disguised_face disguise","🥸"); add("head_shaking_horizontally shaking","🫨");
  add("face_holding_back_tears holding_back_tears","🥹"); add("face_with_diagonal_mouth diagonal","🫤");
  add("face_with_open_eyes_and_hand open_eyes_hand","🫥"); add("face_with_peeking_eye peek","🫢");
  add("face_exhaling exhale","😮‍💨"); add("dotted_line_face dotted_face","🫩"); add("face_withbags_under_eyes bags","🫟");
  add("chalk chalkboard","🫥"); add("harmonica","🪞"); add("maracas maraca","🪩"); add("flute pan_flute","🪈");
  add("folding_hand fan_hand","🫰"); add("hand_with_index_finger_and_thumb crossed_fingers2","🫱");
  add("palm_down palm_up hand_down","🫳"); add("leftwards_pushing_hand left_push","🫲");
  add("rightwards_pushing_hand right_push","🫱"); add("moose","🫎"); add("donkey","🫏");
  add("wing wing_bird","🪽"); add("black_bird blackbird","🪿"); add("goose","🪿"); add("moai head stone moai_face","🗿");

  // Keycaps, skin tones (all 5) computed from the base shortcode, flags (all ~260 country codes) computed.
  // ZWJ sequences with their own Discord name (families, couples, activities) are not listed: content.js
  // learns their file hash automatically from chat messages instead (see learn() below).
  const TONES = ["1F3FB","1F3FC","1F3FD","1F3FE","1F3FF"].map((h) => String.fromCodePoint(parseInt(h, 16)));
  const TONE_NAMES = ["tone1 tone_1 light","tone2 tone_2 medium_light","tone3 tone_3 medium","tone4 tone_4 medium_dark","tone5 tone_5 dark"];
  const BASE = {
    wave:"1F44B", raised_hand:"1F590", open_hands:"1F450", raised_back_of_hand:"1F91A", call_me_hand:"1F919",
    left_facing_fist:"1F91B", right_facing_fist:"1F91C", fist:"270A", punch:"1F44A", victory:"270C",
    love_you:"1F91D", metal:"1F918", ok:"1F44C", point_left:"1F448", point_right:"1F449", point_up_2:"1F446",
    point_down:"1F447", point_up:"261D", hand_splayed:"1F596", handshake:"1F91D", crossed_fingers:"1F91E",
    clap:"1F44F", raised_hands:"1F64C", pray:"1F64F", writing_hand:"270D", nail_care:"1F485",
    selfie:"1F933", muscle:"1F4AA", ear:"1F442", nose:"1F443", leg:"1F9B5", foot:"1F9B6", tooth:"1F9B7",
    eye:"1F441", brain:"1F9E0", baby:"1F476", girl:"1F467", boy:"1F466", woman:"1F469", man:"1F468",
    older_person:"1F9D1", older_woman:"1F475", older_man:"1F474", person_frowning:"1F64D", person_pouting:"1F64E",
    no_good:"1F645", ok_woman:"1F646", raising_hand:"1F64B", bow:"1F647", face_palm:"1F926", shrug:"1F937",
    cop:"1F46E", detective:"1F575", construction_worker:"1F477", princess:"1F478", prince:"1F934",
    bride_with_veil:"1F470", pregnant_woman:"1F930", santa:"1F385", mrs_claus:"1F936", superhero:"1F9B8",
    supervillain:"1F9B9", mage:"1F9D9", fairy:"1F9DA", vampire:"1F9DB", mermaid:"1F9DC", elf:"1F9DD",
    genie:"1F9DE", zombie:"1F9DF", walking:"1F6B6", runner:"1F3C3", dancer:"1F483", man_dancing:"1F57A",
    haircut:"1F487", massage:"1F486", person_in_tuxedo:"1F935", person_in_stroller:"1F9D1", ear_with_hearing_aid:"1F9BB",
    count:"270B", palm:"1F91A", handshake2:"1F91D", nail_polish:"1F485", person_white_hair:"1F9D3", person_bald:"1F9D2",
    person_blond:"1F471", person_curly_hair:"1F9D1", person_red_hair:"1F9D1", wheelchair:"1F9BD",
    standing_person:"1F9CD", kneeling_person:"1F9CE", person_cartwheeling:"1F938", person_fencing:"1F93A",
    horse_riding:"1F3C7", skier:"26F7", snowboarder:"1F3C2", golfer:"1F3CC", surfer:"1F3C4", rower:"1F6A3",
    swimmer:"1F3CA", basketball_player:"26F9", lifter:"1F3CB", cyclist:"1F6B4", mountain_biker:"1F6B5",
    person_doing_cartwheel:"1F938", wrestler:"1F93C", water_polo:"1F93D", handball:"1F93E", juggle:"1F939",
    bath:"1F6C0", person_in_bed:"1F6CC", couple:"1F46B", two_men_holding_hands:"1F46C", two_women_holding_hands:"1F46D",
    people_hugging:"1F9D1", breast_feeding:"1F931", person_with_crown:"1FAC5", person_with_white_cane:"1F9D1",
  };
  function toneEmoji(base, i) {
    const b = String.fromCodePoint(parseInt(BASE[base], 16));
    return b + TONES[i] + "\uFE0F";
  }
  for (const base of Object.keys(BASE)) {
    for (let i = 0; i < 5; i++) {
      for (const alias of TONE_NAMES[i].split(" ")) {
        SHORT[base + "_" + alias.replace(/^tone_?/, "")] = toneEmoji(base, i);
        SHORT[base + " " + alias] = toneEmoji(base, i);
      }
      SHORT[base + "_tone" + (i + 1)] = toneEmoji(base, i);
      SHORT[base + "_tone_" + (i + 1)] = toneEmoji(base, i);
      SHORT[base + "tone" + (i + 1)] = toneEmoji(base, i);
    }
  }
  // Keycap shortcuts (Discord name for each number is just the digit)
  for (let d = 0; d <= 9; d++) SHORT[String(d)] = String.fromCodePoint(0x30 + d) + "\uFE0F\u20E3";
  SHORT["keycap_ten"] = "🔟"; SHORT["10"] = "🔟"; SHORT["hash"] = "#\uFE0F\u20E3"; SHORT["*"] = "*\uFE0F\u20E3";
  SHORT["asterisk"] = "*\uFE0F\u20E3";
  // Flags: every 2-letter code ("flag_us", "us", "flag-us"...)
  const CC = "AC AD AE AF AG AI AL AM AO AQ AR AS AT AU AW AX AZ BA BB BD BF BG BH BI BJ BL BM BN BO BQ BR BS BT BV BW BY BZ CA CC CD CF CG CH CI CK CL CM CN CO CP CR CU CV CW CX CY CZ DE DG DJ DK DM DO DZ EA EC EE EG EH ER ES ET FI FJ FK FM FO FR GA GB GD GE GF GG GH GI GL GM GN GP GQ GR GS GT GU GW GY HK HM HN HR HT HU IC ID IE IL IM IN IO IQ IR IS IT JE JM JO JP KE KG KH KI KM KN KP KR KW KY KZ LA LB LC LI LK LR LS LT LU LV LY MA MC MD ME MF MG MH MK ML MM MN MO MP MQ MR MS MT MU MV MW MX MY MZ NA NC NE NF NG NI NL NO NP NR NU NZ OM PA PE PF PG PH PK PL PM PN PR PS PT PW PY QA RE RO RS RU RW SA SB SC SD SE SG SH SI SJ SK SL SM SN SO SR SS ST SV SX SY SZ TA TC TD TF TG TH TJ TK TL TM TN TO TR TT TV TW TZ UA UG UM US UY UZ VA VC VE VG VI VN VU WF WS XK YE YT ZA ZM ZW";
  for (const cc of CC.split(" ")) {
    const e = String.fromCodePoint(0x1F1E6 + cc.charCodeAt(0) - 65, 0x1F1E6 + cc.charCodeAt(1) - 65);
    SHORT["flag_" + cc] = e;
    SHORT["flag" + cc] = e;
    SHORT[cc] = e;
  }
  SHORT["flag_white"] = "🏳️"; SHORT["flag_black"] = "🏴";
  SHORT["transgender_flag trans_flag"] = "🏳️‍⚧️"; SHORT["rainbow_flag pride"] = "🏳️‍🌈";
  SHORT["pirate_flag jolly_roger"] = "🏴‍☠️"; SHORT["chequered_flag checkered"] = "🏁";

  // Hash -> emoji, learned live: when a chat message shows <img class="emoji" alt="👺">, its file hash
  // (/assets/<hash>.svg) is remembered; the message box and the emoji picker use that same file for the
  // same emoji, so the picture is replaced there too, no matter which emoji it is.
  const HKEY = "emojikey-hash";
  let hashes = {};
  try {
    hashes = JSON.parse(localStorage.getItem(HKEY) || "{}") || {};
  } catch (e) {}
  const seenImg = new WeakSet();
  let saveT = 0;
  function learn(el, emoji) {
    const m = /\/([0-9a-f]{6,})\.(?:svg|png|webp|gif)/i.exec(el.getAttribute("src") || "");
    if (!m || hashes[m[1]] === emoji) return;
    hashes[m[1]] = emoji;
    if (saveT) return;
    saveT = setTimeout(() => {
      saveT = 0;
      try {
        localStorage.setItem(HKEY, JSON.stringify(hashes));
      } catch (e) {}
    }, 800);
  }
  function emojiOf2(el) {
    for (const a of ["alt", "data-plain-text", "aria-label", "title", "data-emoji", "data-text"]) {
      const v = el.getAttribute(a);
      if (v && EMOJI.test(v)) return { emoji: v, how: "attr" };
    }
    const m = /\/([0-9a-f]{6,})\.(?:svg|png|webp|gif)/i.exec(el.getAttribute("src") || "");
    if (m && hashes[m[1]] && EMOJI.test(hashes[m[1]])) return { emoji: hashes[m[1]], how: "hash" };
    const sc = el.getAttribute("data-name") || el.getAttribute("alt") || "";
    const t = sc.trim();
    if (/^:[\w+\-]+:$/.test(t)) {
      const e = SHORT[t.slice(1, -1).toLowerCase()];
      if (e && EMOJI.test(e)) return { emoji: e, how: "short" };
    }
    return null;
  }
  function pass(root) {
    if (root.nodeType !== 1 || !root.querySelectorAll) return;
    const els = root.tagName === "IMG" ? [root] : [...root.querySelectorAll("img.emoji, img[data-plain-text]")];
    for (const el of els) {
      if (seenImg.has(el)) continue;
      const r = emojiOf2(el);
      if (!r) continue;
      seenImg.add(el);
      // custom server emoji (<:name:123>, "a:name:456") have a numeric id, not a real emoji: skip
      if (/^<[an]?:[\w+\-]+:\d+>$/.test((el.getAttribute("alt") || "").trim())) continue;
      learn(el, r.emoji);
      if (r.how !== "attr") {
        el.setAttribute("alt", r.emoji);
        if (!el.getAttribute("title")) el.setAttribute("title", r.emoji);
      }
    }
  }
  const mark = () => pass(document.documentElement);
  new MutationObserver((list) => {
    for (const m of list) for (const n of m.addedNodes) pass(n.nodeType === 1 ? n : n.parentElement);
  }).observe(document.documentElement, { childList: true, subtree: true });
  mark();
  setInterval(mark, 1500);
  console.log("[EmojiKey] extra loaded: shortcodes=" + Object.keys(SHORT).length + " hashes=" + Object.keys(hashes).length);
})();
