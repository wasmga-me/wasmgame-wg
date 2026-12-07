for(var i in _root)
{
   removeMovieClip(_root[i]);
}
_quality = "MEDIUM";
_global.funlock = true;
gameSong = new Sound();
gameSong.attachSound("dofa");
deathSong = new Sound();
deathSong.attachSound("moon");
death = new Sound();
death.attachSound("death");
menuding = new Sound();
menuding.attachSound("menu");
bloop = new Sound();
bloop.attachSound("bloop");
tutsong = new Sound();
tutsong.attachSound("ab2");
_root.gameSong.stop();
