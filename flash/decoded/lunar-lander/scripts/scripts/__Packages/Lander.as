class Lander
{
   var acceleration;
   var angle;
   var boulderCrash;
   var cosTheta;
   var crashState;
   var currentMass;
   var damageLandingSpeed;
   var fuelLowAlarmSounded;
   var fuelOutAlarmSounded;
   var hardLandingSpeed;
   var inMotion;
   var initialFuel;
   var intervalID;
   var landingSpeed;
   var lastCount;
   var lastT;
   var massEmpty;
   var maxThrust;
   var mySoundMaker;
   var pos;
   var remainingFuel;
   var sinTheta;
   var softLandingSpeed;
   var specificI;
   var t;
   var theView;
   var thrust;
   var thrustOn;
   var velocity;
   var pi = 3.141592653589793;
   function Lander(pos, velocity, soundTarget, soundTarget2, theView)
   {
      this.pos = pos;
      this.velocity = velocity;
      this.acceleration = new Object();
      this.mySoundMaker = new SoundMaker(soundTarget,soundTarget2);
      this.theView = theView;
      this.initialize();
   }
   function initialize()
   {
      this.acceleration.x = 0;
      this.acceleration.y = 0;
      this.angle = 0;
      this.cosTheta = 1;
      this.sinTheta = 0;
      this.massEmpty = 6839;
      this.initialFuel = 816.5;
      this.remainingFuel = this.initialFuel;
      this.currentMass = this.massEmpty + this.initialFuel;
      this.maxThrust = 45000;
      this.thrust = 0;
      this.specificI = 3050;
      this.softLandingSpeed = 2;
      this.hardLandingSpeed = 6;
      this.damageLandingSpeed = 12;
      this.mySoundMaker.soundThrustOff();
      this.mySoundMaker.soundAlarm();
      this.boulderCrash = false;
      this.fuelLowAlarmSounded = false;
      this.fuelOutAlarmSounded = false;
   }
   function reInitialize(xInit, yInit)
   {
      this.pos.x = xInit;
      this.pos.y = yInit;
      this.velocity.x = 0;
      this.velocity.y = 0;
      this.initialize();
   }
   function evolveOneTimeStep()
   {
      var _loc2_ = (getTimer() - this.lastT) / 1000;
      this.t += _loc2_;
      var _loc10_ = this.pos.x;
      var _loc5_ = this.pos.y;
      var _loc7_ = this.velocity.x;
      var _loc6_ = this.velocity.y;
      var _loc8_ = this.currentMass;
      var _loc3_;
      var _loc4_;
      var _loc9_ = this.thrust;
      if(_loc5_ >= 0)
      {
         if(_loc5_ > 0)
         {
            this.crashState = "inFlight";
            this.landingSpeed = undefined;
         }
         _loc3_ = _loc9_ * this.cosTheta / _loc8_ - Constants.g;
         _loc4_ = _loc9_ * this.sinTheta / _loc8_;
      }
      else if(_loc5_ < 0 && this.crashState == "inFlight")
      {
         this.landingSpeed = Math.pow(_loc7_ * _loc7_ + _loc6_ * _loc6_,0.5);
         _loc3_ = _loc4_ = 0;
         _loc6_ = _loc7_ = 0;
         _loc5_ = 0;
         this.cosTheta = 1;
         this.sinTheta = 0;
         this.setThrust(0);
         if(this.landingSpeed < this.softLandingSpeed && this.angle < 0.2)
         {
            this.crashState = "softLanded";
            this.angle = 0;
         }
         else if(this.landingSpeed < this.hardLandingSpeed && this.angle < 0.2)
         {
            this.crashState = "hardLanded";
            this.angle = 0;
         }
         else
         {
            this.crashState = "crashLanded";
            this.setRemainingFuel(0);
            this.angle = 0;
            this.mySoundMaker.soundExplosion(1);
         }
      }
      _loc10_ = _loc10_ + _loc2_ * _loc7_ + 0.5 * _loc2_ * _loc2_ * _loc4_;
      _loc5_ = _loc5_ + _loc2_ * _loc6_ + 0.5 * _loc2_ * _loc2_ * _loc3_;
      _loc7_ += _loc4_ * _loc2_;
      _loc6_ += _loc3_ * _loc2_;
      if(_loc5_ <= 0 && _loc6_ < 0 && this.crashState != "inFlight")
      {
         _loc5_ = 0;
         _loc7_ = _loc6_ = 0;
         _loc4_ = _loc3_ = 0;
      }
      this.pos = {x:_loc10_,y:_loc5_};
      this.velocity = {x:_loc7_,y:_loc6_};
      this.acceleration = {x:_loc4_,y:_loc3_};
      this.useFuel(_loc2_);
      this.lastT = getTimer();
   }
   function startMotion()
   {
      this.t = 0;
      this.lastT = getTimer();
      this.lastCount = 1;
      this.intervalID = setInterval(this,"evolveOneTimeStep",40);
      this.crashState = "inFlight";
      this.landingSpeed = undefined;
      this.inMotion = true;
   }
   function stopMotion()
   {
      clearInterval(this.intervalID);
      this.inMotion = false;
   }
   function restartMotion()
   {
      this.lastT = getTimer();
      this.intervalID = setInterval(this,"evolveOneTimeStep",40);
      this.inMotion = true;
   }
   function crash()
   {
      this.stopMotion();
      trace("CRASH!");
   }
   function setPos(pos)
   {
      this.pos = pos;
   }
   function setVelocity(velocity)
   {
      this.velocity = velocity;
   }
   function setAcceleration(acceleration)
   {
      this.acceleration = acceleration;
   }
   function useFuel(dt)
   {
      this.remainingFuel -= this.thrust * dt / this.specificI;
      if(this.remainingFuel / this.initialFuel < 0.1 && !this.fuelLowAlarmSounded)
      {
         this.mySoundMaker.soundAlarm(1);
         this.fuelLowAlarmSounded = true;
      }
      if(this.remainingFuel == 0 && !this.fuelOutAlarmSounded)
      {
         this.mySoundMaker.soundAlarm(3);
         this.fuelOutAlarmSounded = true;
      }
      this.currentMass = this.massEmpty + this.remainingFuel;
      if(this.remainingFuel < 0)
      {
         this.remainingFuel = 0;
         this.thrust = 0;
      }
   }
   function increaseThrust()
   {
      this.setThrust(this.thrust + 0.05 * this.maxThrust);
   }
   function decreaseThrust()
   {
      this.setThrust(this.thrust - 0.05 * this.maxThrust);
   }
   function setThrust(thrust)
   {
      if(this.remainingFuel > 0)
      {
         if(thrust >= 0 && thrust <= this.maxThrust)
         {
            this.thrust = thrust;
            this.thrustOn = true;
            if(thrust == this.maxThrust)
            {
               this.mySoundMaker.soundThrust();
            }
            else if(thrust > 0 && thrust < this.maxThrust)
            {
               this.mySoundMaker.adjustThrustSound(100 * thrust / this.maxThrust);
            }
            else if(thrust == 0)
            {
               this.mySoundMaker.soundThrustOff();
               this.mySoundMaker.adjustThrustSoundOff();
            }
         }
         else if(thrust > this.maxThrust)
         {
            this.thrust = this.maxThrust;
            this.mySoundMaker.adjustThrustSound(100 * thrust / this.maxThrust);
         }
      }
   }
   function angleRight()
   {
      if(this.crashState != "crashLanded")
      {
         this.theView.landerHolder_mc.lander_mc.rightThrust_mc.gotoAndPlay("begin");
         this.mySoundMaker.soundSideThrust(1);
      }
      if(this.crashState == "inFlight")
      {
         this.angle += 3 * this.pi / 180;
         this.cosTheta = Math.cos(this.angle);
         this.sinTheta = Math.sin(this.angle);
      }
   }
   function angleLeft()
   {
      if(this.crashState != "crashLanded")
      {
         this.theView.landerHolder_mc.lander_mc.leftThrust_mc.gotoAndPlay("begin");
         this.mySoundMaker.soundSideThrust(1);
      }
      if(this.crashState == "inFlight")
      {
         this.angle -= 3 * this.pi / 180;
         this.cosTheta = Math.cos(this.angle);
         this.sinTheta = Math.sin(this.angle);
      }
   }
   function getFuelInitial()
   {
      return this.initialFuel;
   }
   function setRemainingFuel(remainingFuel)
   {
      this.remainingFuel = remainingFuel;
   }
}
