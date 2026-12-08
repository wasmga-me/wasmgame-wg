class PowerUpManager implements Observer
{
   var bottomBound;
   var collisionID;
   var i;
   var idCounter;
   var leftBound;
   var pUpMax;
   var pUpTotal;
   var powerUpClips;
   var powerUps;
   var randomID;
   var rightBound;
   var targetClip_mc;
   var targetPlayer;
   var topBound;
   var utility;
   function PowerUpManager(targetClip, player, top, right, bottom, left)
   {
      this.utility = new util.Util();
      this.bottomBound = bottom;
      this.topBound = top;
      this.leftBound = left;
      this.rightBound = right;
      this.powerUps = new Array();
      this.powerUpClips = new Array();
      this.pUpTotal = 0;
      this.pUpMax = 3;
      this.targetClip_mc = targetClip;
      this.targetPlayer = player;
      this.idCounter = 0;
      this.randomID = setInterval(this,"addRandomPowerUp",5000);
      this.collisionID = setInterval(this,"checkCollisions",32);
   }
   function addPowerUp(powerUpID, xPos, yPos)
   {
      var _loc2_ = new PowerUp(this,this.targetClip_mc,this.targetPlayer,powerUpID,this.pUpTotal,"pUp" + this.idCounter,xPos,yPos);
      this.pUpTotal++;
      this.idCounter++;
      this.i = 0;
      while(this.i < this.powerUps.length)
      {
         if(_loc2_ != this.powerUps[this.i])
         {
            this.powerUps.push(_loc2_);
         }
         this.i++;
      }
   }
   function addRandomPowerUp()
   {
      var _loc3_;
      var _loc2_;
      var _loc4_;
      var _loc0_;
      if(this.pUpTotal <= this.pUpMax)
      {
         _loc3_ = this.utility.randomNum(this.leftBound,this.rightBound);
         _loc2_ = this.utility.randomNum(this.topBound,this.bottomBound);
         _loc4_ = 1;
         if((_loc0_ = _loc4_) !== 1)
         {
            this.addPowerUp("power_up",_loc3_,_loc2_);
         }
         else
         {
            this.addPowerUp("power_up",_loc3_,_loc2_);
         }
      }
   }
   function removePowerUp(pUp)
   {
      var _loc2_ = this.powerUps.length;
      this.i = 0;
      while(this.i < _loc2_)
      {
         if(pUp == this.powerUps[this.i])
         {
            this.powerUps.splice(this.i,1);
         }
         this.i++;
      }
   }
   function checkCollisions()
   {
      this.i = 0;
      var _loc3_;
      var _loc2_;
      while(this.i < this.powerUps.length)
      {
         _loc3_ = this.powerUps[this.i].get_clip();
         _loc2_ = new Object();
         _loc2_.x = _loc3_._x;
         _loc2_.y = _loc3_._y;
         this.targetClip_mc.localToGlobal(_loc2_);
         if(_loc2_.x > Stage.width / 2 - _loc3_._width && _loc2_.x < Stage.width / 2 + _loc3_._width && _loc2_.y > Stage.height / 2 - _loc3_._height && _loc2_.y < Stage.height / 2 + _loc3_._height)
         {
            this.powerUps[this.i].activate();
         }
         this.i++;
      }
   }
   function update(o, infoObj)
   {
      if(infoObj.msg === "PowerUp destroyed")
      {
         this.pUpTotal--;
      }
   }
   function get_powerUps()
   {
      return this.powerUps;
   }
   function get_powerUpClips()
   {
      this.powerUpClips = new Array();
      this.i = 0;
      while(this.i < this.powerUps.length)
      {
         if(this.powerUps[this.i] == undefined)
         {
            this.powerUps.splice(this.i,1);
         }
         this.powerUpClips[this.i] = this.powerUps[this.i].get_clip();
         this.i++;
      }
      return this.powerUpClips;
   }
}
