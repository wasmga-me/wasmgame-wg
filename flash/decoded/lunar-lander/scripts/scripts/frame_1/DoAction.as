function init()
{
   this.createEmptyMovieClip("soundTarget_mc",_root.getNextHighestDepth());
   this.createEmptyMovieClip("soundTarget2_mc",_root.getNextHighestDepth());
   this.attachMovie("GUIPanel","GUIPanel_mc",_root.getNextHighestDepth());
   this.attachMovie("moreGUI","moreGUI_mc",_root.getNextHighestDepth());
   this.createEmptyMovieClip("view_mc",_root.getNextHighestDepth());
   this.createEmptyMovieClip("view2_mc",_root.getNextHighestDepth());
   this.view2_mc.attachMovie("resetButton","resetButton_mc",_root.view2_mc.getNextHighestDepth());
   this.view2_mc.attachMovie("scoreReadout","scoreReadout_mc",_root.view2_mc.getNextHighestDepth());
   this.view2_mc.attachMovie("helpButton","helpButton_mc",_root.view2_mc.getNextHighestDepth());
   this.view2_mc.attachMovie("pausedSign","pausedSign_mc",_root.view2_mc.getNextHighestDepth());
   this.view_mc.attachMovie("boulders","boulders_mc",_root.view_mc.getNextHighestDepth());
   this.view_mc.attachMovie("landerHolder","landerHolder_mc",_root.view_mc.getNextHighestDepth());
   this.view_mc.attachMovie("landingLine","landingLine_mc",_root.view_mc.getNextHighestDepth());
   this.view_mc.attachMovie("landingSpots","landingSpots_mc",_root.view_mc.getNextHighestDepth());
   this.attachMovie("introPlaque","introPlaque_mc",_root.getNextHighestDepth());
   this.attachMovie("boulderCrashReport","boulderCrashReport_mc",_root.getNextHighestDepth());
   this.attachMovie("landingSpeedReport","landingSpeedReport_mc",_root.getNextHighestDepth());
   this.attachMovie("helpPlaque","helpPlaque_mc",_root.getNextHighestDepth());
   Util.setXYPosition(_root.view_mc.landingLine_mc,stageW / 2,0.9285 * stageH);
   Util.setXYPosition(_root.view_mc.landingSpots_mc,stageW / 2,0.9275 * stageH);
   Util.setXYPosition(_root.view_mc.boulders_mc,stageW / 2,0.9285 * stageH);
   Util.setXYPosition(_root.view_mc.landerHolder_mc,0.2 * stageW,0.5 * stageH);
   Util.setXYPosition(_root.introPlaque_mc,0.35 * stageW,0.5 * stageH);
   Util.setXYPosition(_root.boulderCrashReport_mc,0.45 * stageW,0.2 * stageH);
   Util.setXYPosition(_root.landingSpeedReport_mc,0.45 * stageW,0.4 * stageH);
   Util.setXYPosition(_root.helpPlaque_mc,0.5 * stageW,0.5 * stageH);
   Util.setXYPosition(_root.moreGUI_mc,0.9 * stageW,0.65 * stageH);
   Util.setXYPosition(_root.GUIPanel_mc,0.9 * stageW,0.3 * stageH);
   Util.setXYPosition(_root.view2_mc.resetButton_mc,0.95 * stageW,0.97 * stageH);
   Util.setXYPosition(_root.view2_mc.scoreReadout_mc,0.75 * stageW,0.97 * stageH);
   Util.setXYPosition(_root.view2_mc.helpButton_mc,0.85 * stageW,0.97 * stageH);
   Util.setXYPosition(_root.view2_mc.pausedSign_mc,0.5 * stageW,0.3 * stageH);
   _root.boulderCrashReport_mc._visible = false;
   _root.landingSpeedReport_mc._visible = false;
   this.view2_mc.pausedSign_mc._visible = false;
   this.view_mc.landerHolder_mc.velAccArrows_mc._visible = false;
   _root.helpPlaque_mc._visible = false;
   this.startButton = new ControlButton(_root.introPlaque_mc.startButton_mc,"Start",null);
   this.resetButton = new ControlButton(_root.view2_mc.resetButton_mc,"Reset",_root.reset);
   _root.view2_mc.helpButton_mc.onRollOver = function()
   {
      if(_root.motionPaused)
      {
         this.gotoAndStop(5);
      }
      else
      {
         this.gotoAndStop(2);
      }
   };
   _root.view2_mc.helpButton_mc.onRollOut = function()
   {
      if(_root.motionPaused)
      {
         this.gotoAndStop("unPause");
      }
      else
      {
         this.gotoAndStop(1);
      }
   };
   _root.view2_mc.helpButton_mc.onPress = function()
   {
      if(_root.motionPaused)
      {
         this.gotoAndStop(1);
      }
      else
      {
         this.gotoAndStop("unPause");
      }
      _root.help();
   };
   _root.view2_mc.helpButton_mc.onReleaseOutside = this.onRelease;
   this.view_mc.landerHolder_mc.lander_mc.rightThrust_mc.gotoAndStop("blank");
   this.view_mc.landerHolder_mc.lander_mc.leftThrust_mc.gotoAndStop("blank");
   pointC = new Object();
   pointR = new Object();
   pointL = new Object();
   Nmag = 0;
   mag = 1;
   nbrLandings = 0;
   this.motionPaused = false;
   myKeyListener.onKeyDown = function()
   {
      var _loc3_ = Key.getCode();
      switch(_loc3_)
      {
         case 37:
            _root.myLander.angleLeft();
            break;
         case 39:
            _root.myLander.angleRight();
            break;
         case 38:
            _root.myLander.increaseThrust();
            break;
         case 40:
            _root.myLander.decreaseThrust();
            break;
         case 32:
            if(_root.myLander.thrust == 0)
            {
               _root.myLander.setThrust(maxThrust);
            }
            else
            {
               _root.myLander.setThrust(0);
            }
            break;
         case 80:
            if(this.motionPaused)
            {
               this.motionPaused = false;
               _root.myLander.restartMotion();
               _root.myLander.mySoundMaker.soundAlarm();
               _root.view2_mc.pausedSign_mc._visible = false;
            }
            else
            {
               this.motionPaused = true;
               _root.myLander.stopMotion();
               stopAllSounds();
               _root.view2_mc.pausedSign_mc._visible = true;
            }
            break;
         case 82:
            _root.reset();
         default:
            return;
      }
   };
   Key.addListener(myKeyListener);
   position = new Object();
   velocity = new Object();
   initX = 45;
   initY = 50;
   position.x = initX;
   position.y = initY;
   velocity.x = velocity.y = 0;
   myLander = new Lander(position,velocity,_root.soundTarget_mc,_root.soundTarget2_mc,_root.view_mc);
   maxThrust = this.myLander.maxThrust;
   myScoreKeeper = new ScoreKeeper(_root.view_mc,_root.myLander);
   _root.view2_mc.scoreReadout_mc.score_txt.text = String(_root.myScoreKeeper.score);
   var _loc4_ = new edu.colorado.phet.flashcommon.FlashCommon(edu.colorado.phet.flashcommon.CommonButtons.LOCATION_UPPER_LEFT);
   myInternationalizer = new Internationalizer(this.simStrings);
}
function startMotion()
{
   crashRightDetected = false;
   crashLeftDetected = false;
   this.myLander.startMotion();
}
function startGame()
{
   this.startMotion();
   this.onEnterFrame = updateGame;
}
function updateGame()
{
   var _loc4_ = _root.myLander.pos.x;
   var _loc5_ = _root.myLander.pos.y;
   this.view_mc.landerHolder_mc._x = _loc4_ * pixPerMeter;
   this.view_mc.landerHolder_mc._y = 0.9 * this.stageH - _loc5_ * pixPerMeter;
   this.detectBoulderCrash();
   this.detectLanding();
   this.updateGauges();
   pointC.x = this.view_mc.landerHolder_mc._x;
   pointC.y = this.view_mc.landerHolder_mc._y;
   _root.view_mc.localToGlobal(pointC);
   if(pointC.y > _root.stageH * 0.75 && Nmag < 1)
   {
      mag *= 3;
      Nmag += 1;
      this.resetView(this.view_mc,mag,_root.view_mc.landerHolder_mc._x);
   }
   if(pointC.y < _root.stageH * 0.05 && Nmag > -2)
   {
      mag /= 3;
      Nmag -= 1;
      this.resetView(this.view_mc,mag,_root.view_mc.landerHolder_mc._x);
   }
   if(pointC.x < stageW * 0.1 * mag)
   {
      _root.view_mc._x = 0.1 * mag * stageW - this.mag * _root.view_mc.landerHolder_mc._x;
   }
   if(pointC.x > stageW * 0.9)
   {
      _root.view_mc._x = 0.9 * stageW - this.mag * _root.view_mc.landerHolder_mc._x;
   }
   this.view_mc.landerHolder_mc.lander_mc._rotation = this.myLander.angle * radToDeg;
   var _loc6_ = this.myLander.thrust;
   var _loc3_ = _loc6_ / maxThrust;
   this.view_mc.landerHolder_mc.lander_mc.thrust_mc._yscale = 200 * _loc3_;
   this.view_mc.landerHolder_mc.lander_mc.thrust_mc._alpha = 20 + 60 * _loc3_;
   if(arrowsShown)
   {
      this.updateArrows();
   }
}
function updateGauges()
{
   this.GUIPanel_mc.artificialHorizon_mc.gymbal_mc._rotation = this.myLander.angle * radToDeg;
   this.GUIPanel_mc.height_mc.height_txt.text = String(Math.round(this.myLander.pos.y));
   this.GUIPanel_mc.thrust_mc.height_txt.text = String(Math.round(this.myLander.thrust));
   this.GUIPanel_mc.range_mc.range_txt.text = String(Math.round(this.myLander.pos.x));
   this.GUIPanel_mc.fuelGauge_mc.update();
   this.GUIPanel_mc.vY_mc.update();
   this.GUIPanel_mc.vX_mc.update();
}
function detectLanding()
{
   if(this.myLander.crashState == "inFlight" && this.landerLanded)
   {
      this.landerLanded = false;
      _root.boulderCrashReport_mc._visible = false;
      _root.landingSpeedReport_mc._visible = false;
   }
   var _loc3_;
   var _loc4_;
   if(this.myLander.crashState != "inFlight" && !this.landerLanded)
   {
      this.landerLanded = true;
      this.myScoreKeeper.updateLandings();
      this.view2_mc.scoreReadout_mc.score_txt.text = String(this.myScoreKeeper.score);
      _root.nbrLandings += 1;
      _root.view_mc.attachMovie("landingMark","landingMark" + nbrLandings,_root.view_mc.getNextHighestDepth());
      Util.setXYPosition(_root.view_mc["landingMark" + nbrLandings],_root.view_mc.landerHolder_mc._x,_root.view_mc.landerHolder_mc._y + _root.view_mc.landerHolder_mc.lander_mc.landerBody_mc._height * 0.38);
      _loc3_ = _root.landingSpeedReport_mc;
      _loc3_._visible = true;
      _loc4_ = String(Math.round(this.myLander.landingSpeed * 10) / 10);
      _loc3_.message1_txt.text = this.landingSpeed_str + _loc4_ + " m/s";
      if(this.myLander.crashState == "softLanded")
      {
         _loc3_.message2_txt.text = this.softLanding_str;
      }
      else if(this.myLander.crashState == "hardLanded")
      {
         _loc3_.message2_txt.text = this.hardLanding_str;
      }
      else if(this.myLander.crashState == "crashLanded" && _loc4_ <= _root.myLander.damageLandingSpeed)
      {
         _loc3_.message2_txt.text = this.crashDamaged_str;
         _root.view_mc.landerHolder_mc.lander_mc.landerBody_mc.gotoAndStop("bottomDamage");
      }
      else if(this.myLander.crashState == "crashLanded" && _loc4_ > _root.myLander.damageLandingSpeed)
      {
         _loc3_.message2_txt.text = this.crashKilled_str;
         _root.view_mc.landerHolder_mc.lander_mc.landerBody_mc.gotoAndStop("destroyed");
      }
      _loc3_.message3_txt.text = String(_root.myScoreKeeper.nbrSoftLandings);
      _loc3_.message4_txt.text = String(_root.myScoreKeeper.nbrHardLandings);
   }
   if(_root.myLander.boulderCrash)
   {
      _root.boulderCrashReport_mc._visible = true;
   }
}
function updateArrows()
{
   var _loc6_ = this.myLander.velocity.x;
   var _loc5_ = this.myLander.velocity.y;
   var _loc8_ = this.myLander.acceleration.x;
   var _loc7_ = this.myLander.acceleration.y;
   var _loc9_ = Math.pow(_loc6_ * _loc6_ + _loc5_ * _loc5_,0.5);
   var _loc10_ = Math.pow(_loc8_ * _loc8_ + _loc7_ * _loc7_,0.5);
   var _loc3_ = this.view_mc.landerHolder_mc.velAccArrows_mc.vel_mc;
   var _loc4_ = this.view_mc.landerHolder_mc.velAccArrows_mc.acc_mc;
   var _loc2_ = 15;
   _loc3_._rotation = 0;
   _loc4_._rotation = 0;
   _loc3_._width = _loc2_ * _loc9_;
   _loc3_._height = 0.25 * _loc2_ * _loc9_;
   _loc4_._width = _loc2_ * _loc10_;
   _loc4_._height = 0.25 * _loc2_ * _loc10_;
   _loc3_._rotation = (- radToDeg) * Math.atan2(_loc5_,_loc6_);
   _loc4_._rotation = (- radToDeg) * Math.atan2(_loc7_,_loc8_);
}
function detectBoulderCrash()
{
   var _loc3_ = _root.view_mc.landerHolder_mc;
   var _loc4_ = 0.45 * _loc3_.lander_mc.landerBody_mc._width;
   var _loc5_ = 0.32 * _loc3_.lander_mc.landerBody_mc._height;
   pointR.x = _loc3_._x + _loc4_;
   pointR.y = _loc3_._y + _loc5_;
   pointL.x = _loc3_._x - _loc4_;
   pointL.y = _loc3_._y + _loc5_;
   _root.view_mc.localToGlobal(pointR);
   _root.view_mc.localToGlobal(pointL);
   s;
   this.crashRightDetected = this.view_mc.boulders_mc.hitTest(pointR.x,pointR.y,true);
   this.crashLeftDetected = this.view_mc.boulders_mc.hitTest(pointL.x,pointL.y,true);
   if(crashRightDetected & !_root.myLander.boulderCrash)
   {
      _root.myLander.setThrust(0);
      _root.myLander.velocity.x = -2;
      _root.myLander.angle = -10 / radToDeg;
      _root.myLander.boulderCrash = true;
      _root.view_mc.landerHolder_mc.lander_mc.landerBody_mc.gotoAndStop("rightDamage");
      _root.myLander.setRemainingFuel(0);
   }
   if(crashLeftDetected & !_root.myLander.boulderCrash)
   {
      _root.myLander.setThrust(0);
      _root.myLander.velocity.x = 2;
      _root.myLander.angle = 10 / radToDeg;
      _root.myLander.boulderCrash = true;
      _root.view_mc.landerHolder_mc.lander_mc.landerBody_mc.gotoAndStop("leftDamage");
      _root.myLander.setRemainingFuel(0);
   }
}
function crashLander()
{
   trace("Lander Crashed!");
}
function help()
{
   if(!this.motionPaused)
   {
      this.motionPaused = true;
      _root.helpPlaque_mc._visible = true;
      _root.myLander.stopMotion();
      stopAllSounds();
      _root.view2_mc.pausedSign_mc._visible = true;
   }
   else
   {
      this.motionPaused = false;
      _root.helpPlaque_mc._visible = false;
      _root.myLander.restartMotion();
      stopAllSounds();
      _root.view2_mc.pausedSign_mc._visible = false;
   }
}
function reset()
{
   _root.myLander.reInitialize(_root.initX,_root.initY);
   _root.myScoreKeeper.initialize();
   _root.view2_mc.scoreReadout_mc.score_txt.text = String(_root.myScoreKeeper.score);
   _root.boulderCrashReport_mc._visible = false;
   _root.landingSpeedReport_mc._visible = false;
   var _loc2_ = 1;
   while(_loc2_ <= nbrLandings)
   {
      _root.view_mc["landingMark" + _loc2_].removeMovieClip();
      _loc2_ = _loc2_ + 1;
   }
   _root.nbrLandings = 0;
   _root.view_mc._xscale = _root.view_mc._yscale = 100;
   _root.view_mc._x = _root.view_mc._y = 0;
   _root.view_mc.landerHolder_mc.lander_mc.landerBody_mc.gotoAndStop("good");
   mag = 1;
   Nmag = 0;
}
function resetView(view_mc, mag, xMC)
{
   view_mc._xscale = 100 * mag;
   view_mc._yscale = 100 * mag;
   view_mc._x = stageW / 2 - mag * xMC;
   view_mc._y = stageH * (1 - mag);
}
function trackViewLeft()
{
   clip._x = 0.1 * stageW - mag * _root.view_mc.landerHolder_mc._x;
}
function trackViewRight()
{
   clip._x = 0.95 * stageW - mag * _root.view_mc.landerHolder_mc._x;
}
function show(thingie)
{
   trace(thingie._name + ":+" + thingie);
}
_level0.backupSimName = "lunar-lander";
var stageH = Util.STAGEH;
var stageW = Util.STAGEW;
var pixPerMeter = 7;
var position;
var velocity;
var initX;
var initY;
var pointC;
var pointR;
var pointL;
var Nmag;
var mag;
var myLander;
var myScoreKeeper;
var myKeyListener = new Object();
var maxThrust;
var landingSpeed;
var nbrLandings;
var landingSpeed_str = "Landing speed = ";
var softLanding_str = "Soft Landing.";
var hardLanding_str = "Hard Landing";
var crashDamaged_str = "Crash landing, legs damaged.";
var crashKilled_str = "Crash landing, crew killed.";
var crashRightDetected = false;
var crashLeftDetected = false;
var arrowsShown = false;
var landerLanded;
var motionPaused;
var pi = 3.141592653589793;
var radToDeg = 180 / pi;
var resetButton;
var startButton;
var countryCode;
var simStrings = new edu.colorado.phet.flashcommon.SimStrings("lunar-lander-strings",countryCode);
var myInternationalizer;
this.onEnterFrame = function()
{
   trace("Loading XML.");
   if(simStrings.isLoaded())
   {
      this.onEnterFrame = null;
      this.init();
   }
};
stop();
