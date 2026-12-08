function syori()
{
   var _loc1_ = _root;
   if(_loc1_.birdmode != true)
   {
      if(!(_loc1_.hitoHP <= 0 || _loc1_.hito2HP <= 0) || sinifrag)
      {
         if(_loc1_.camera == mydepth || sinifrag)
         {
            if(frag > 0)
            {
               frag--;
               rootaddx = ((- this._x) * (_loc1_._xscale / 100) - _loc1_._x + 200) / (3 / (_loc1_._xscale / 100));
               rootaddy = ((- this._y) * (_loc1_._xscale / 100) - _loc1_._y + 150) / (3 / (_loc1_._xscale / 100));
               _loc1_._x += rootaddx;
               _loc1_._y += rootaddy;
               _loc1_.sign._x -= rootaddx / (_loc1_._xscale / 100);
               _loc1_.sign._y -= rootaddy / (_loc1_._xscale / 100);
            }
            else if(frag <= 0 && frag > -50)
            {
               if(_loc1_.turn == 1 && _loc1_.hitoHP > 0 || _loc1_.hito2HP <= 0)
               {
                  frag--;
                  rootaddx = ((- _loc1_.hito._x) * (_loc1_._xscale / 100) - _loc1_._x + 200) / 5;
                  rootaddy = ((- (_loc1_.hito._y - 50)) * (_loc1_._xscale / 100) - _loc1_._y + 150) / 5;
                  _loc1_._x += rootaddx;
                  _loc1_._y += rootaddy;
                  _loc1_.sign._x -= rootaddx / (_loc1_._xscale / 100);
                  _loc1_.sign._y -= rootaddy / (_loc1_._xscale / 100);
               }
               else
               {
                  frag--;
                  rootaddx = ((- _loc1_.hito2._x) * (_loc1_._xscale / 100) - _loc1_._x + 200) / 5;
                  rootaddy = ((- (_loc1_.hito2._y - 50)) * (_loc1_._xscale / 100) - _loc1_._y + 150) / 5;
                  _loc1_._x += rootaddx;
                  _loc1_._y += rootaddy;
                  _loc1_.sign._x -= rootaddx / (_loc1_._xscale / 100);
                  _loc1_.sign._y -= rootaddy / (_loc1_._xscale / 100);
               }
            }
         }
      }
   }
}
stop();
frag = 5;
_root.camera++;
divide = 6;
addx /= divide;
addy /= divide;
maziaddx = this._x;
maziaddy = this._y;
if(_root.critical)
{
   kaku = Math.atan2(addy,addx) * 180 / 3.141593 * -1;
   if(kaku >= 45 && kaku <= 135)
   {
      cri = true;
   }
}
this.onEnterFrame = function()
{
   var _loc1_ = _root;
   var _loc2_ = this;
   if(_loc1_.birdmode != true)
   {
      if(!(_loc1_.hitoHP <= 0 || _loc1_.hito2HP <= 0) || sinifrag)
      {
         if(_loc1_.camera == mydepth || sinifrag)
         {
            frag--;
            if(frag < 0)
            {
               rootaddx = ((- _loc2_._x) * (_loc1_._xscale / 100) - _loc1_._x + 200) / (3 / (_loc1_._xscale / 100));
               rootaddy = ((- _loc2_._y) * (_loc1_._xscale / 100) - _loc1_._y + 150) / (3 / (_loc1_._xscale / 100));
               _loc1_._x += rootaddx;
               _loc1_._y += rootaddy;
               _loc1_.sign._x -= rootaddx / (_loc1_._xscale / 100);
               _loc1_.sign._y -= rootaddy / (_loc1_._xscale / 100);
            }
         }
      }
   }
   addy += _loc1_.gravity / divide;
   addx += _loc1_.wind / divide;
   if(norotation != true)
   {
      _loc2_._rotation = Math.atan2(addy,addx) * 180 / 3.141593;
   }
   i = 0;
   while(i < divide)
   {
      maziaddx += addx;
      maziaddy += addy;
      _loc2_._x = maziaddx;
      _loc2_._y = maziaddy;
      if(_loc1_.mato.hitTest(_loc2_._x,_loc2_._y,false))
      {
         _loc2_.gotoAndStop(4);
         break;
      }
      if(_loc1_.hitoatari.hitTest(_loc2_._x,_loc2_._y,false))
      {
         sibuki = 3;
         if(_loc2_._y < 250)
         {
            _loc1_.hitoHP--;
            sibuki = 11;
            if(cri)
            {
               _loc1_.hitoHP--;
               sibuki += 15;
            }
         }
         _loc2_.gotoAndStop(3);
         break;
      }
      if(_loc1_.hitoatari2.hitTest(_loc2_._x,_loc2_._y,false))
      {
         sibuki = 3;
         if(_loc2_._y < 250)
         {
            _loc1_.hito2HP--;
            sibuki = 11;
            if(cri)
            {
               _loc1_.hito2HP--;
               sibuki += 15;
            }
         }
         _loc2_.gotoAndStop(3);
         break;
      }
      if(_loc2_._y > 265)
      {
         magari = _loc2_.yanoe._currentframe;
         _loc2_.gotoAndStop(2);
         _loc2_.sasari.gotoAndStop(magari);
         break;
      }
      if(_loc1_.yaba["ya" + (_loc1_.depth - 1)].yanoe._currentframe == 1)
      {
         if(Math.sqrt((_loc1_.yaba["ya" + (_loc1_.depth - 1)]._x - _loc1_.yaba["ya" + _loc1_.depth]._x) * (_loc1_.yaba["ya" + (_loc1_.depth - 1)]._x - _loc1_.yaba["ya" + _loc1_.depth]._x) + (_loc1_.yaba["ya" + (_loc1_.depth - 1)]._y - _loc1_.yaba["ya" + _loc1_.depth]._y) * (_loc1_.yaba["ya" + (_loc1_.depth - 1)]._y - _loc1_.yaba["ya" + _loc1_.depth]._y)) < 15)
         {
            _loc1_.yaba["ya" + (_loc1_.depth - 1)].addx = Math.random() * 2 - 1;
            _loc1_.yaba["ya" + (_loc1_.depth - 1)].addy = Math.random() * 2 - 1;
            _loc1_.yaba["ya" + (_loc1_.depth - 1)].yanoe.gotoAndStop(Math.ceil(Math.random() * 2) + 1);
            _loc1_.yaba["ya" + _loc1_.depth].addx = Math.random() * 2 - 1;
            _loc1_.yaba["ya" + _loc1_.depth].addy = Math.random() * 2 - 1;
         }
      }
      i++;
   }
};
