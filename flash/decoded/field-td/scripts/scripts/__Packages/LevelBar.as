class LevelBar extends MovieClip
{
   var increment;
   var posX;
   function LevelBar()
   {
      super();
   }
   function CreateLevels(levels)
   {
      this.Clear();
      this.setMask();
      var _loc3_ = 1;
      var _loc11_;
      var _loc10_;
      var _loc4_;
      var _loc5_;
      while(_loc3_ < levels.length)
      {
         _loc11_ = levels[_loc3_];
         _loc4_ = _loc11_.color;
         _loc5_ = this.HEXtoRGB(_loc4_);
         if(_loc11_.immune)
         {
            _loc10_ = "IMMUNE";
         }
         else if(_loc11_.flying)
         {
            _loc10_ = "FLYING";
         }
         else if(_loc11_.speed > 1)
         {
            _loc10_ = "FAST";
         }
         else if(_loc11_.delay < 14)
         {
            _loc10_ = "GROUP";
         }
         else if(_loc11_.spawn > 1)
         {
            _loc10_ = "SPAWN";
         }
         else
         {
            _loc10_ = "NORMAL";
         }
         if(_loc11_.count < 4)
         {
            _loc10_ = "BOSS";
         }
         this.attachMovie("LevelBarItem","levelBarItem" + (_loc3_ - 1),_loc3_ - 1,{_x:(_loc3_ - 1) * 60,_y:0,txt:_loc10_,fc:_loc4_,lvl:_loc11_.level});
         _loc3_ = _loc3_ + 1;
      }
      this.Reset();
      this.setMask(_root.Interface.levelMaskBar);
   }
   function Clear()
   {
      var _loc2_ = 0;
      var _loc3_;
      while(_loc2_ < this.getNextHighestDepth())
      {
         _loc3_ = this["levelBarItem" + _loc2_];
         _loc3_.removeMovieClip();
         _loc2_ = _loc2_ + 1;
      }
   }
   function HEXtoRGB(hex)
   {
      var _loc1_ = !isNaN(hex) ? hex : parseInt(hex,16);
      var _loc4_ = _loc1_ >> 16;
      var _loc5_ = (_loc1_ ^ _loc4_ << 16) >> 8;
      var _loc3_ = _loc1_ ^ _loc4_ << 16 ^ _loc5_ << 8;
      return {r:_loc4_,g:_loc5_,b:_loc3_};
   }
   function SetLevel(level, timeToLevel, lastLevel)
   {
      if(!lastLevel)
      {
         this.increment = 60 / (timeToLevel * 24);
         this.posX = 60 + (- level) * 60;
      }
      else
      {
         this.increment = 0;
         this.posX = 60 + (- level) * 60;
      }
      this._x = this.posX;
   }
   function onEnterFrame()
   {
      if(_root.game.gameState == 1)
      {
         this.posX -= this.increment;
         this._x = int(this.posX);
      }
   }
   function Reset()
   {
      this._x = 60;
   }
}
