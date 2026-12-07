onClipEvent(load){
   function decompte()
   {
      var _loc1_ = _parent;
      this.onEnterFrame = function()
      {
         var _loc1_ = _parent;
         if(waitAframe == undefined)
         {
            waitAframe = "defined";
         }
         else
         {
            _loc1_._parent.v.score += 5 * positionNum;
            _loc1_._parent.score = _loc1_._parent.v.score;
            _loc1_._parent.v.bonus += 5 * positionNum;
            _loc1_._parent.bonus = "+" add _loc1_._parent.v.bonus;
            _loc1_._parent.MCbonus.play();
            if(_loc1_._parent["food" + (positionNum - 1)].objectFixe != undefined)
            {
               _loc1_._parent["food" + (positionNum - 1)].objectFixe.decompte();
            }
            else
            {
               _loc1_._parent.v.sandwichHeight = 1;
               if(_loc1_._parent.v.endSandwich == true)
               {
                  _loc1_._parent.controler.FiniSandwiche();
               }
               _loc1_._parent.sfx.gotoAndStop("stopMunche");
            }
            _loc1_.gotoAndStop("inactive");
         }
      };
   }
   positionNum = _parent._name.slice(4,6);
   if(_parent._parent.v.tempFood != 0)
   {
      this._x = _parent._parent.barre._x - 175;
      this.gotoAndStop(_parent._parent.v.tempFood);
      _parent._parent.v.tempFood = 0;
   }
   if(_parent._parent.folowObjOrient == undefined)
   {
      _parent._parent.folowObjOrient = -1;
   }
   _parent._parent.folowObjOrient *= -1;
   this._xscale = 100 * _parent._parent.folowObjOrient;
   this._x = _parent._parent["food" add (positionNum - 1)].objectFixe._x;
   this.onEnterFrame = function()
   {
      var _loc1_ = _parent;
      var _loc3_ = this;
      var _loc2_;
      if(!_loc1_._parent.v.pause)
      {
         _loc2_ = _loc1_._parent.v.sandwichHeight / 2;
         _loc2_ -= Math.abs(_loc2_ - positionNum);
         _loc2_ *= 2;
         var plateauX = _loc1_._parent.barre._x - 175;
         if(positionNum == 1)
         {
            _loc3_._x = plateauX;
         }
         else
         {
            _loc3_._x += 2 * positionNum / 100 * _loc1_._parent.v.move;
            if(_loc3_._x > plateauX + (2 * positionNum + _loc2_))
            {
               _loc3_._x = plateauX + (2 * positionNum + _loc2_);
               if(!_loc1_._parent.v.moving)
               {
                  _loc1_._parent.v.move *= -0.7;
               }
            }
            else if(_loc3_._x < plateauX - (2 * positionNum + _loc2_))
            {
               _loc3_._x = plateauX - (2 * positionNum + _loc2_);
               if(!_loc1_._parent.v.moving)
               {
                  _loc1_._parent.v.move *= -0.7;
               }
            }
            _loc3_._rotation = _loc3_._x - _loc1_._parent["food" add (positionNum - 1)].objectFixe._x;
         }
      }
   };
}
