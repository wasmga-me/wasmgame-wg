var §\x01§ = 635;
var §\x0f§ = 1;
class Tower extends MovieClip
{
   var arsq;
   var attackRadius;
   var attackRate;
   var bulletScale;
   var freezeLen;
   var game;
   var isspread;
   var onPress;
   var pierceMax;
   var radiusmc;
   var shootPower;
   var spentonme;
   var target;
   var timeSinceLastShot;
   var towerName;
   var type;
   var upgrade1;
   var upgrade2;
   function Tower()
   {
      super();
      this.freezeLen = 0;
      this.pierceMax = 1;
      this.bulletScale = 100;
      this.upgrade1 = false;
      this.upgrade2 = false;
      this.isspread = false;
      this.towerName = "none";
      this.type = "none";
      this.attackRate = 9999999999;
      this.timeSinceLastShot = 0;
      this.onPress = mx.utils.Delegate.create(this,this.Press);
   }
   function Press()
   {
      this.game.SelectTower(this);
   }
   function Init()
   {
      switch(this.type)
      {
         case "dart":
            this.attackRate = 29;
            this.attackRadius = this.game.RANGE_DART;
            this.spentonme = this.game.COST_DART;
            this.shootPower = 20;
            this.towerName = "Dart Tower";
            break;
         case "tack":
            this.attackRate = 55;
            this.attackRadius = this.game.RANGE_TACK;
            this.isspread = true;
            this.spentonme = this.game.COST_TACK;
            this.shootPower = 15;
            this.towerName = "Tack Tower";
            break;
         case "spikey":
            this.attackRate = 130;
            this.attackRadius = this.game.RANGE_SPIKEY;
            this.pierceMax = 2;
            this.shootPower = 12;
            this.isspread = true;
            this.towerName = "Spikey Ball Tower";
            this.spentonme = this.game.COST_SPIKEY;
            break;
         case "bomb":
            this.attackRate = 55;
            this.shootPower = 11;
            this.attackRadius = this.game.RANGE_BOMB;
            this.towerName = "Bomb Tower";
            this.spentonme = this.game.COST_BOMB;
            this.pierceMax = 20;
            break;
         case "ice":
            this.attackRate = 100;
            this.attackRadius = this.game.RANGE_ICE;
            this.towerName = "Ice Tower";
            this.spentonme = this.game.COST_ICE;
            this.bulletScale = 80;
            this.freezeLen = 50;
            this.pierceMax = 20;
            break;
         case "super":
            this.attackRate = 2;
            this.shootPower = 20;
            this.attackRadius = this.game.RANGE_SUPER;
            this.towerName = "Super Monkey";
            this.spentonme = this.game.COST_SUPER;
            this.pierceMax = 1;
      }
      this.radiusmc._width = this.attackRadius * 2;
      this.CalcRadius();
      this.target = null;
      trace(this._x);
      trace(this._y);
   }
   function CalcRadius()
   {
      this.arsq = this.attackRadius * this.attackRadius;
   }
   function Update()
   {
      this.timeSinceLastShot++;
      if(this.timeSinceLastShot > this.attackRate)
      {
         this.Shoot();
      }
   }
   function Shoot()
   {
      this.target = this.GetTarget();
      if(this.target)
      {
         this.timeSinceLastShot = 0;
         if(this.type == "tack" || this.type == "spikey" || this.type == "ice")
         {
            this.target = null;
         }
         this.game.ShootBullet(this,this.target);
      }
   }
   function GetTarget()
   {
      var _loc9_;
      var _loc7_ = 0;
      var _loc8_ = 300;
      if(this.game.curLevel > 42)
      {
         _loc8_ = 400;
      }
      var _loc3_ = 0;
      var _loc2_;
      var _loc6_;
      var _loc5_;
      var _loc4_;
      for(; _loc3_ < _loc8_; _loc3_ = _loc3_ + 1)
      {
         _loc2_ = this.game.bloonholder["bloon" + _loc3_];
         if(!(_loc2_.popped || _loc2_ == undefined))
         {
            if(this.type != "bomb")
            {
               if(_loc2_.frozen)
               {
                  continue;
               }
            }
            _loc6_ = _loc2_._x + _loc2_.inner._x - 10;
            _loc5_ = _loc2_._y + _loc2_.inner._y - 15;
            _loc4_ = this.GetDistSq(this._x,this._y,_loc6_,_loc5_);
            if(_loc4_ < this.arsq)
            {
               if(_loc2_._currentframe / _loc2_._totalframes > _loc7_)
               {
                  _loc7_ = _loc2_._currentframe / _loc2_._totalframes;
                  _loc9_ = _loc2_;
               }
            }
         }
      }
      return _loc9_;
   }
   function GetSpeedRating()
   {
      if(this.attackRate < 4)
      {
         return "hypersonic";
      }
      if(this.attackRate >= 4 && this.attackRate < 24)
      {
         return "very fast";
      }
      if(this.attackRate >= 24 && this.attackRate < 40)
      {
         return "fast";
      }
      if(this.attackRate >= 40 && this.attackRate < 60)
      {
         return "medium";
      }
      if(this.attackRate >= 60 && this.attackRate < 100)
      {
         return "slow";
      }
      if(this.attackRate >= 100)
      {
         return "very slow";
      }
   }
   function GetDistSq(x1, y1, x2, y2)
   {
      var _loc2_ = x1 - x2;
      var _loc1_ = y1 - y2;
      var _loc3_ = _loc2_ * _loc2_ + _loc1_ * _loc1_;
      return _loc3_;
   }
}
