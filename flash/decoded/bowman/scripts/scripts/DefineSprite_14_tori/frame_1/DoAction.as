i = 1;
seido = 6;
this.onMouseUp = function()
{
   oldx = this._x;
   oldy = this._y;
};
hidarihazi = -220;
migihazi = 620;
otita = true;
irutoko = _root._currentframe;
waru = Math.random() * 50 + 50;
sini = Math.random() * 2000;
addx = (Math.random() * 3 + 2) * (- this._x) / Math.abs(this._x);
_xscale = _xscale * (- this._x) / Math.abs(this._x);
this.onEnterFrame = function()
{
   var _loc1_ = _root;
   var _loc2_ = this;
   if(otita)
   {
      _X = _X + addx;
      addy = Math.sin(++sini / waru);
      _Y = _Y + addy;
      if(_X < hidarihazi || _X > migihazi)
      {
         _loc2_.removeMovieClip();
      }
      if(oldx != undefined)
      {
         tesx = (oldx - _loc1_.yaba["ya" + _loc1_.depth]._x) / seido;
         tesy = (oldy - _loc1_.yaba["ya" + _loc1_.depth]._y) / seido;
         kai = 0;
         kai;
         while(kai < seido && !atari)
         {
            if(_loc2_.hitTest(_loc1_.yaba["ya" + _loc1_.depth]._x + kai * tesx,_loc1_.yaba["ya" + _loc1_.depth]._y + kai * tesy,true))
            {
               atari = true;
               _loc1_.yaba["ya" + _loc1_.depth]._x += kai * tesx;
               _loc1_.yaba["ya" + _loc1_.depth]._y += kai * tesy;
               atarix = _loc2_._x - _loc1_.yaba["ya" + _loc1_.depth]._x;
               atariy = _loc2_._y - _loc1_.yaba["ya" + _loc1_.depth]._y;
            }
            kai++;
         }
      }
      if(atari && hit != true)
      {
         song = new Sound();
         song.attachSound("hit2");
         song.start();
         sibuki = 3;
         tikazu = 3;
         i = 1;
         while(i < sibuki + tikazu)
         {
            _loc1_.tidep += 1000;
            _loc1_.attachMovie("ti","ti" + _loc1_.tidep,_loc1_.tidep);
            _loc1_["ti" + _loc1_.tidep]._x = _loc1_.yaba["ya" + _loc1_.depth]._x;
            _loc1_["ti" + _loc1_.tidep]._y = _loc1_.yaba["ya" + _loc1_.depth]._y;
            _loc1_["ti" + _loc1_.tidep].addx = (_loc1_.yaba["ya" + _loc1_.depth].addx + Math.random() * 2 - 1) * 2;
            _loc1_["ti" + _loc1_.tidep].addy = (_loc1_.yaba["ya" + _loc1_.depth].addy + Math.random() * 2 - 1) * 2;
            min = Math.random() * 80;
            _loc1_["ti" + _loc1_.tidep]._xscale = 100 - min;
            _loc1_["ti" + _loc1_.tidep]._yscale = 100 - min;
            _loc1_["ti" + _loc1_.tidep].okure = 0;
            i++;
         }
         _loc1_.yaba["ya" + _loc1_.depth].addx /= 3;
         _loc1_.yaba["ya" + _loc1_.depth].addy /= 3;
         _loc1_.yaba["ya" + _loc1_.depth].norotation = true;
         torinoe.naka.stop();
         konoya = _loc1_.depth;
         hit = true;
      }
      else if(hit)
      {
         _loc2_._x = _loc1_.yaba["ya" + konoya]._x + atarix;
         _loc2_._y = _loc1_.yaba["ya" + konoya]._y + atariy;
         if(_loc1_.yaba["ya" + konoya]._currentframe != 1)
         {
            otita = false;
         }
      }
   }
   else if(Key.isDown(39))
   {
      _loc2_.removeMovieClip();
   }
   if(irutoko != _loc1_._currentframe)
   {
      _loc2_.removeMovieClip();
   }
   oldx = _loc1_.yaba["ya" + _loc1_.depth]._x;
   oldy = _loc1_.yaba["ya" + _loc1_.depth]._y;
};
