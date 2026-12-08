function live()
{
   move();
   if(isCollision(_root.wall.padhit) and _root.constrainer.hitTest(this._x,this._y,true))
   {
      reflect(Math.toStandardAngle(_root.wall.getAngle()));
      firsthit = true;
      _root.wall.gotoAndPlay(2);
      _root.myScore += _root.combibonus;
      _root.combibonus = 0;
      _root.brickcounter = 0;
      _root.hithighlite._visible = false;
   }
}
function move()
{
   _X = _X + vx;
   _Y = _Y - vy;
   var theopstakelNum = obstakellist.length;
   i = 0;
   while(theopstakelNum >= i)
   {
      var thisObstakel = obstakellist[i];
      if(isCollision(_root[thisObstakel]) and firsthit)
      {
         reflect(Math.toStandardAngle(_root[thisObstakel].getAngle()));
         _root[thisObstakel].gotoAndPlay(2);
      }
      i++;
   }
   var theTileNum = gTargetList.length;
   i = 0;
   while(theTileNum >= i)
   {
      var thisTile = gTargetList[i];
      if(isCollision(_root[thisTile]) and firsthit)
      {
         reflect(Math.toStandardAngle(_root[thisTile].getAngle()));
         _root[thisTile].Play();
         gTargetList.splice(i,1);
      }
      i++;
   }
   if(gTargetList.length == 0)
   {
      _root.gotoAndStop(_root._currentframe + 1);
      _root.beginlevel = false;
      this._x = originx;
      this._y = originy;
      vx = originvx;
      vy = originvy;
      firsthit = false;
      _root.gotimer = false;
   }
   if(0 >= _X or _X >= 300)
   {
      this._x = originx;
      this._y = originy;
      vx = originvx;
      vy = originvy;
      firsthit = false;
      _root.beginlevel = false;
      _root.go._visible = true;
      _root["live" add _root.numLives].gotoAndPlay(2);
      if(_root.numLives == 1)
      {
         _root.startscreen.gotoAndStop("gameover");
         _root.startscreen._visible = true;
         _root.gotimer = false;
      }
      else
      {
         _root.numLives -= 1;
      }
   }
   if(0 >= _Y or _Y >= 300)
   {
      this._x = originx;
      this._y = originy;
      vx = originvx;
      vy = originvy;
      firsthit = false;
      _root.beginlevel = false;
      _root.go._visible = true;
      _root["live" add _root.numLives].gotoAndPlay(2);
      if(_root.numLives == 1)
      {
         _root.startscreen.gotoAndStop("gameover");
         _root.startscreen._visible = true;
         _root.gotimer = false;
      }
      else
      {
         _root.numLives -= 1;
      }
   }
}
function isCollision(wall)
{
   return wall.hitTest(_X + vx,_Y - vy,true);
}
function reflect(wallAngle)
{
   var r = 2 * wallAngle - this.getVelAngle();
   r *= 0.017453292519943295;
   var v = this.getVelMagnitude();
   vx = v * Math.cos(r);
   vy = v * Math.sin(r);
}
function getVelAngle()
{
   return Math.toStandardAngle(Math.atan2(vy,vx) * 180 / 3.141592653589793);
}
function getVelMagnitude()
{
   return Math.sqrt(vx * vx + vy * vy);
}
Math.toStandardAngle = function(a)
{
   while(360 < a)
   {
      a -= 360;
   }
   while(a < 0)
   {
      a += 360;
   }
   return a;
};
