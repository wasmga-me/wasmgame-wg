function newSound(file, vol, fixed, loop)
{
   soundMCCount++;
   SOUND.createEmptyMovieClip("SMC" + soundMCCount,soundMCCount);
   SOUND["SMC" + soundMCCount].fixed = fixed;
   var _loc1_ = new Sound(SOUND["SMC" + soundMCCount]);
   _loc1_.attachSound(file);
   if(vol == undefined)
   {
      vol = 100;
   }
   if(SFX == false)
   {
      vol = 0;
   }
   _loc1_.setVolume(vol / 10);
   _loc1_.start(0,loop);
   if(SOUND["SMC" + (soundMCCount - 30)].fixed != true)
   {
      SOUND["SMC" + (soundMCCount - 30)].removeMovieClip();
   }
}
levelNo = 1;
timer = 0;
_root.musicOn = true;
musicBox.gotoAndStop(2);
Color.prototype.setTint = function(r, g, b, amount)
{
   var _loc2_ = new Object();
   _loc2_.ra = _loc2_.ga = _loc2_.ba = 100 - amount;
   var _loc3_ = amount / 100;
   _loc2_.rb = r * _loc3_;
   _loc2_.gb = g * _loc3_;
   _loc2_.bb = b * _loc3_;
   this.setTransform(_loc2_);
};
createEmptyMovieClip("SOUND",1);
var soundMCCount = 0;
var soundLimit = 0;
