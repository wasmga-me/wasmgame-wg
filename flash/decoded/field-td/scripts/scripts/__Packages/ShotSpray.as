class ShotSpray extends MovieClip
{
   var damage;
   var dx;
   var dy;
   var shotCount;
   var shotNum;
   var tick;
   var timeToLive;
   var timeToSpawn;
   function ShotSpray()
   {
      super();
      this.tick = this.timeToSpawn;
   }
   function SetTarget(c, t)
   {
      this._x = t._x;
      this._y = t._y;
      this.shotNum = this.shotCount;
      this.dx = c._x - t._x;
      this.dy = c._y - t._y;
      var _loc4_ = Math.sqrt(this.dx * this.dx + this.dy * this.dy);
      var _loc2_ = 10 / _loc4_;
      this.dx *= _loc2_;
      this.dy *= _loc2_;
   }
   function onEnterFrame()
   {
      this.tick--;
      var _loc3_;
      if(this.tick == 0 && this.shotNum > 0)
      {
         _loc3_ = _root.game.shotField.getNextHighestDepth();
         _root.game.shotField.attachMovie("ShotSpray","shot" + _loc3_,_loc3_,{_x:this._x + this.dx,_y:this._y + this.dy,dx:this.dx,dy:this.dy,shotCount:this.shotCount,shotNum:this.shotNum - 1,timeToSpawn:this.timeToSpawn,timeToLive:this.timeToLive,damage:this.damage});
      }
      if(this.tick <= - this.timeToLive)
      {
         this.removeMovieClip();
      }
   }
}
