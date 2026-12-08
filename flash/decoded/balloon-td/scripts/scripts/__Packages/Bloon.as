var §\x01§ = 681;
var §\x0f§ = 1;
class Bloon extends MovieClip
{
   var blewup;
   var freezer;
   var frozen;
   var game;
   var inner;
   var onEnterFrame;
   var parentBlewUp;
   var popped;
   var rank;
   var timeFrozen;
   function Bloon()
   {
      super();
      this.rank = 0;
      this.popped = false;
      this.frozen = false;
      this.blewup = false;
      this.parentBlewUp = false;
      this.timeFrozen = 0;
      this.inner.gotoAndStop(random(50));
      this.cacheAsBitmap = true;
      this.onEnterFrame = mx.utils.Delegate.create(this,this.Update);
   }
   function Update()
   {
      if(this.popped)
      {
         return undefined;
      }
      if(this.frozen)
      {
         this.timeFrozen++;
         if(this.timeFrozen > this.freezer.freezeLen || this.timeFrozen > 100)
         {
            this.frozen = false;
            this.inner.inner.freeze.gotoAndStop(1);
            this.play(); //unpopped
         }
      }
      var _loc5_ = 0;
      var _loc2_;
      var _loc4_;
      var _loc3_;
      while(_loc5_ < this.game.bulletlist.length)
      {
         _loc2_ = this.game.bulletlist[_loc5_];
         if(_loc2_.isspread)
         {
            _loc4_ = 1;
            while(_loc4_ < 9)
            {
               _loc3_ = _loc2_[_loc2_.type + "" + _loc4_];
               if(_loc3_._visible && !_loc3_.c)
               {
                  _loc3_.c = true;
                  if(this.inner.hitTest(_loc3_.inner.hitbit))
                  {
                     _loc2_.pierceCount++;
                     if(_loc2_.pierceCount >= _loc2_.pierceMax)
                     {
                        _loc3_._visible = false;
                     }
                     if(!this.frozen)
                     {
                        this.Pop();
                     }
                     else
                     {
                        trace("CLINK");
                        _loc2_.pierceCount += 5;
                        this.game.frozenClink.start();
                     }
                     return undefined;
                  }
               }
               else if(_loc3_.c)
               {
                  _loc3_.c = false;
               }
               _loc4_ = _loc4_ + 1;
            }
         }
         if(this.inner.hitTest(_loc2_.hitbit))
         {
            _loc2_.pierceCount++;
            if(_loc2_.pierceCount >= _loc2_.pierceMax)
            {
               _loc2_.DeleteMe();
            }
            if(_loc2_.type == "bomb" && !_loc2_.hashit)
            {
               _loc2_.hashit = true;
               _loc2_.vx = _loc2_.vy = 0;
               _loc2_.gotoAndPlay(2);
            }
            if(_loc2_.type == "ice")
            {
               if(!this.frozen && this.rank < 6)
               {
                  this.inner.inner.freeze.gotoAndPlay("drawOn");
                  this.frozen = true;
                  this.timeFrozen = 0;
                  this.freezer = _loc2_.shooter;
                  this.stop();
               }
            }
            else if(!this.frozen)
            {
               this.Pop(_loc2_.type);
            }
            else if(_loc2_.type == "bomb")
            {
               this.Pop(_loc2_.type);
            }
            else
            {
               this.game.frozenClink.start();
            }
            return undefined;
         }
         _loc5_ = _loc5_ + 1;
      }
   }
   function GotToEnd()
   {
      this.game.Escaped(this);
      this.RemoveMe(false);
   }
   function RemoveMe(phit)
   {
      if(phit)
      {
         this.game.PoppedOne();
         if(this.rank > 1)
         {
            if(this.rank < 5)
            {
               this.game.NewBloon(this.rank - 1,this._currentframe / this._totalframes,this._x,this._y,this._name);
            }
            else
            {
               this.game.NewBloon(4,(this._currentframe + 5) / this._totalframes,this._x,this._y,this._name);
               this.game.NewBloon(4,(this._currentframe - 5) / this._totalframes,this._x,this._y);
            }
         }
      }
      this.removeMovieClip();
   }
   function Pop(ptype)
   {
      this.popped = true;
      if(ptype == "bomb")
      {
         if(this.rank == 5)
         {
            this.popped = false;
            return undefined;
         }
         this.blewup = true;
         this.RemoveMe(true);
      }
      else
      {
         this.popped = true;
         this.inner.gotoAndPlay("pop");
      }
   }
}
