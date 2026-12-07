stop();
if(_parent.fallObjOrient == undefined)
{
   _parent.fallObjOrient = -1;
}
_parent.fallObjOrient *= -1;
this._xscale = 100 * _parent.fallObjOrient;
this.onEnterFrame = function()
{
   var _loc1_ = _parent;
   var _loc2_ = this;
   var _loc3_;
   if(_loc1_.v.referenceFrame - _loc1_._currentframe < -9)
   {
      _loc2_.removeMovieClip();
   }
   else if(_loc1_.v.pause != true)
   {
      if(_Y < 410)
      {
         _Y = _Y + _loc1_.v.speedDown;
         if(_loc1_.v.gameover == true or _loc1_.v.endSandwich == true)
         {
            _loc2_.removeMovieClip();
         }
         else if(_loc1_.v.sandwichHeight == 1)
         {
            if(_Y > _loc1_.barre._y - 3 && _Y < _loc1_.barre._y + _loc1_.v.speedDown * 2 && _X > _loc1_.barre._x - 30 && _X < _loc1_.barre._x + 30)
            {
               if(RandomElement <= 11)
               {
                  _loc1_.v.tempFood = RandomElement;
                  _loc1_["food" + _loc1_.v.sandwichHeight].Xoffset = _loc2_._x;
                  _loc1_["food" + _loc1_.v.sandwichHeight].gotoAndPlay("follow");
                  _loc1_.v.sandwichHeight++;
                  _loc2_.onEnterFrame = _loc2_.removeMovieClip();
               }
               else
               {
                  _loc1_.barre.gotoAndPlay("YARK");
                  _loc1_.barre.action = "YARK";
                  _loc1_.v.nbrLife--;
                  _loc1_.Life = _loc1_.v.nbrLife;
                  _loc1_.tete.gotoAndPlay("blink");
                  _loc2_.play();
                  _loc2_.onEnterFrame = null;
               }
            }
         }
         else
         {
            _loc3_ = _loc1_["food" + (_loc1_.v.sandwichHeight - 1)];
            if(_Y > _loc3_._y - 3 && _Y < _loc3_._y + _loc1_.v.speedDown * 2 && _X > _loc3_.objectFixe._x + 125 && _X < _loc3_.objectFixe._x + 225)
            {
               if(RandomElement <= 11)
               {
                  _loc1_.v.tempFood = RandomElement;
                  _loc1_["food" + _loc1_.v.sandwichHeight].gotoAndPlay("follow");
                  _loc1_.v.sandwichHeight++;
               }
               else if(RandomElement == _loc1_.v.breadSlice)
               {
                  _loc1_.v.tempFood = RandomElement;
                  _loc1_["food" + _loc1_.v.sandwichHeight].gotoAndPlay("bread");
                  _loc1_.v.sandwichHeight++;
                  _loc1_.v.endSandwich = true;
                  _loc1_.sfx.gotoAndStop("munche");
                  _loc1_.v.bonus = 0;
               }
               else
               {
                  _loc1_.barre.gotoAndPlay("YARK");
                  _loc1_.barre.action = "YARK";
                  _loc1_.v.nbrLife--;
                  _loc1_.Life = _loc1_.v.nbrLife;
                  _loc1_.tete.gotoAndPlay("blink");
                  _loc2_.play();
                  _loc2_.onEnterFrame = null;
                  return;
               }
               _loc2_.onEnterFrame = _loc2_.removeMovieClip();
            }
         }
      }
      else
      {
         _loc2_.removeMovieClip();
      }
   }
};
