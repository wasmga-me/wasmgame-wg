package
{
   import Box2D.Collision.*;
   import Box2D.Collision.Shapes.*;
   import Box2D.Common.Math.*;
   import Box2D.Dynamics.*;
   import flash.display.MovieClip;
   import flash.display.Sprite;
   import flash.events.Event;
   import flash.events.MouseEvent;
   import flash.media.SoundChannel;
   import flash.utils.getDefinitionByName;
   import flash.utils.getTimer;
   import flash.xml.*;
   
   public class PlayLevel extends MovieClip
   {
      
      public static var mouseYWorld:Number;
      
      public static var mouseXWorld:Number;
      
      internal var lXML:XML;
      
      internal var lvlTime:Number = 0;
      
      internal var lvl:int;
      
      internal var allStable:Boolean = false;
      
      internal var clicksUsed:int = 0;
      
      internal var lvlPassedmc:MovieClip;
      
      internal var bgframe:String;
      
      internal var endLvlCDCnt:Number = 0;
      
      internal var lvlStartTime:Number = 0;
      
      public var m_iterations:int = 15;
      
      internal var bonusCoverMC:MovieClip;
      
      internal var cdSC:SoundChannel;
      
      public var m_timeStep:Number = 0.8 / 30;
      
      internal var lvlFailedmc:MovieClip;
      
      internal var cdStarted:Boolean = false;
      
      internal var checkingmc:MovieClip;
      
      internal var lvlFailed:Boolean = false;
      
      internal var pausebtn_h:MovieClip;
      
      internal var ticking:Boolean;
      
      internal var lvlPassed:Boolean = false;
      
      public var m_world:b2World;
      
      private var mousePVec:b2Vec2 = new b2Vec2();
      
      internal var allKilled:Boolean = false;
      
      internal var lvlPausedmc:MovieClip;
      
      internal var allStableCD:int = 0;
      
      internal var main:Object;
      
      internal var walkthroughbtn_h:MovieClip;
      
      internal var lvlPaused:Boolean = false;
      
      internal var exitSRP:MovieClip;
      
      internal var bgbtn:MovieClip;
      
      public function PlayLevel(param1:*, param2:*)
      {
         super();
         main = param1;
         lvl = param2;
         lvlStartTime = getTimer();
         box2dinit();
         init();
      }
      
      public function box2dinit() : *
      {
         var _loc1_:b2AABB = null;
         var _loc2_:b2Vec2 = null;
         var _loc3_:Boolean = false;
         addEventListener(Event.ENTER_FRAME,Update,false,0,true);
         _loc1_ = new b2AABB();
         _loc1_.lowerBound.Set(-100,-100);
         _loc1_.upperBound.Set(100,100);
         _loc2_ = new b2Vec2(0,0);
         _loc3_ = true;
         m_world = new b2World(_loc1_,_loc2_,_loc3_);
      }
      
      public function mmPressed(param1:*) : *
      {
         main.ReMakeMainMenu();
      }
      
      internal function getCode(param1:MouseEvent) : void
      {
         main.ShowCode("p");
      }
      
      internal function UnpausePressed(param1:MouseEvent) : *
      {
         lvlPaused = false;
         removeChild(lvlPausedmc);
      }
      
      public function EditPressed(param1:*) : *
      {
         main.EditThisLevel();
      }
      
      public function lsPressed(param1:*) : *
      {
         main.MakeLevelSelector();
      }
      
      internal function UpdateT(param1:*) : *
      {
         if(!cdStarted && !lvlFailed)
         {
            lvlTime = (getTimer() - lvlStartTime) / 1000;
         }
      }
      
      public function RetryPressed(param1:MouseEvent) : *
      {
         main.RetryLevel();
      }
      
      public function OutOfBounds() : *
      {
         if(!lvlFailed && !lvlPassed)
         {
            lvlFailed = true;
            if(cdStarted)
            {
               trace("remove it");
               removeChild(checkingmc);
            }
            if(lvl == -1)
            {
               lvlFailedmc = new custom_lvlfailed_mc();
               lvlFailedmc.retrybtn.addEventListener(MouseEvent.CLICK,RetryPressed);
               lvlFailedmc.mmbtn.addEventListener(MouseEvent.CLICK,mmPressed);
               lvlFailedmc.editbtn.addEventListener(MouseEvent.CLICK,EditPressed);
            }
            else
            {
               main.gameTime += lvlTime;
               lvlFailedmc = new lvlfailed_mc();
               lvlFailedmc.retrybtn.addEventListener(MouseEvent.CLICK,RetryPressed);
               lvlFailedmc.lsbtn.addEventListener(MouseEvent.CLICK,lsPressed);
               lvlFailedmc.mgbtn.addEventListener(MouseEvent.CLICK,mgPressed);
               lvlFailedmc.walkthroughbtn.addEventListener(MouseEvent.CLICK,main.WalkthroughPressed);
            }
            addChild(lvlFailedmc);
            if(ticking)
            {
               cdSC.stop();
               ticking = false;
            }
         }
      }
      
      internal function MouseDown(param1:MouseEvent) : *
      {
         var _loc2_:b2Body = null;
         var _loc3_:MovieClip = null;
         var _loc4_:SoundChannel = null;
         if(!lvlPaused && GetBodyAtMouse(true) != null)
         {
            _loc2_ = GetBodyAtMouse(true);
            if(_loc2_.m_userData.s.t == "save" || _loc2_.m_userData.s.t == "hardkill")
            {
               trace("SQUEEK");
            }
            else
            {
               var _loc6_:int = int(clicksUsed + 1);
               clicksUsed = _loc6_;
               _loc3_ = new pop_mc();
               _loc3_.x = _loc2_.m_userData.x;
               _loc3_.y = _loc2_.m_userData.y;
               addChild(_loc3_);
               DestroyMe(_loc2_);
               if(main.sfxOn)
               {
                  _loc4_ = main.s_pop.play(0,1);
               }
            }
         }
      }
      
      internal function PauseGame(param1:MouseEvent) : *
      {
         trace("friggin pause ok!");
         lvlPaused = true;
         if(lvl == -1)
         {
            lvlPausedmc = new custom_lvlpaused_mc();
            lvlPausedmc.resetbtn.addEventListener(MouseEvent.CLICK,RetryPressed);
            lvlPausedmc.resumebtn.addEventListener(MouseEvent.CLICK,UnpausePressed);
            lvlPausedmc.editbtn.addEventListener(MouseEvent.CLICK,EditPressed);
         }
         else
         {
            lvlPausedmc = new lvlpaused_mc();
            lvlPausedmc.resetbtn.addEventListener(MouseEvent.CLICK,RetryPressed);
            lvlPausedmc.resumebtn.addEventListener(MouseEvent.CLICK,UnpausePressed);
            lvlPausedmc.lsbtn.addEventListener(MouseEvent.CLICK,lsPressed);
            lvlPausedmc.walkthroughbtn.addEventListener(MouseEvent.CLICK,main.WalkthroughPressed);
         }
         addChild(lvlPausedmc);
      }
      
      public function CreateLandscape() : *
      {
         var _loc5_:XMLList = null;
         var _loc6_:XML = null;
         _loc5_ = lXML.shapes.children();
         for each(_loc6_ in _loc5_)
         {
            AddShape(_loc6_);
         }
      }
      
      public function Update(param1:Event) : void
      {
         var _loc2_:b2Vec2 = null;
         var _loc3_:b2Vec2 = null;
         var _loc4_:b2Vec2 = null;
         var _loc5_:Number = NaN;
         var _loc6_:b2Body = null;
         bonusCoverMC.x = mouseX;
         bonusCoverMC.y = mouseY;
         if(!lvlPassed && !lvlPaused)
         {
            UpdateMouseWorld();
            allKilled = true;
            allStable = true;
            m_world.Step(m_timeStep,m_iterations);
            _loc6_ = m_world.m_bodyList;
            while(_loc6_)
            {
               if(_loc6_.m_userData is Sprite)
               {
                  _loc2_ = _loc6_.GetWorldCenter();
                  if(_loc6_.m_userData.s.d == 1)
                  {
                     _loc3_ = new b2Vec2(0,_loc6_.GetMass() * 10);
                  }
                  else if(_loc6_.m_userData.s.d == 2)
                  {
                     _loc3_ = new b2Vec2(_loc6_.GetMass() * -10,0);
                  }
                  else if(_loc6_.m_userData.s.d == 3)
                  {
                     _loc3_ = new b2Vec2(0,_loc6_.GetMass() * -10);
                  }
                  else if(_loc6_.m_userData.s.d == 4)
                  {
                     _loc3_ = new b2Vec2(_loc6_.GetMass() * 10,0);
                  }
                  else
                  {
                     _loc3_ = new b2Vec2(0,0);
                  }
                  _loc4_ = _loc6_.GetLinearVelocity();
                  _loc5_ = Math.abs(_loc4_.x) + Math.abs(_loc4_.y);
                  if(_loc5_ < 0.2)
                  {
                     if(_loc6_.m_userData.icon.currentFrame != 1)
                     {
                        _loc6_.m_userData.icon.gotoAndStop(1);
                     }
                  }
                  else if(_loc5_ < 1)
                  {
                     if(_loc6_.m_userData.icon.currentFrame != 2)
                     {
                        _loc6_.m_userData.icon.gotoAndStop(2);
                     }
                  }
                  else if(_loc5_ < 4)
                  {
                     if(_loc6_.m_userData.icon.currentFrame != 3)
                     {
                        _loc6_.m_userData.icon.gotoAndStop(3);
                     }
                  }
                  else if(_loc5_ < 20)
                  {
                     if(_loc6_.m_userData.icon.currentFrame != 4)
                     {
                        _loc6_.m_userData.icon.gotoAndStop(4);
                     }
                  }
                  if(_loc5_ > 0.001)
                  {
                     allStable = false;
                  }
                  if(!_loc6_.IsSleeping())
                  {
                     _loc6_.ApplyForce(_loc3_,_loc2_);
                  }
                  if(_loc6_.m_userData.s.t == "kill" || _loc6_.m_userData.s.t == "hardkill")
                  {
                     allKilled = false;
                  }
                  _loc6_.m_userData.x = _loc6_.GetPosition().x * 30;
                  _loc6_.m_userData.y = _loc6_.GetPosition().y * 30;
                  _loc6_.m_userData.shape.rotation = _loc6_.GetAngle() * 180 / Math.PI;
                  if(_loc6_.m_userData.y > 800 || _loc6_.m_userData.y < -500 || _loc6_.m_userData.x > 800 || _loc6_.m_userData.x < -500)
                  {
                     if(_loc6_.m_userData.s.t == "save")
                     {
                        OutOfBounds();
                     }
                     DestroyMe(_loc6_);
                  }
               }
               _loc6_ = _loc6_.m_next;
            }
            if(allKilled && allStable && lvlTime > 3 && !cdStarted && !lvlFailed)
            {
               cdStarted = true;
               checkingmc = new checking_mc();
               checkingmc.x = 5;
               checkingmc.y = 457;
               addChild(checkingmc);
            }
            if(cdStarted && !lvlFailed)
            {
               if(allStable)
               {
                  var _loc8_:int = int(allStableCD + 1);
                  allStableCD = _loc8_;
                  if(allStableCD > 30)
                  {
                     removeChild(checkingmc);
                     lvlComplete();
                  }
               }
               endLvlCDCnt += 1.5;
               if(endLvlCDCnt > 358)
               {
                  lvlComplete();
               }
            }
         }
      }
      
      public function init() : *
      {
         addEventListener(MouseEvent.MOUSE_DOWN,MouseDown,false,0,true);
         bgbtn = new bg_mc();
         if(lvl == -1)
         {
            ++main.lvlAttempts;
            bgbtn.lvltxt.text = "attempt " + main.lvlAttempts;
            lXML = main.customLevelXML;
         }
         else
         {
            bgbtn.lvltxt.text = lvl + "/45";
            lXML = main.levels.child("level")[lvl - 1].copy();
         }
         bgbtn.bg.gotoAndStop(lXML.bg);
         bgbtn.toplefttxt.text = lXML.title;
         addChild(bgbtn);
         CreateLandscape();
         pausebtn_h = new pausebtn_mc();
         pausebtn_h.x = 595;
         pausebtn_h.y = 463;
         pausebtn_h.pausebtn.addEventListener(MouseEvent.MOUSE_DOWN,PauseGame,false,0,true);
         addChild(pausebtn_h);
         if(lvl > -1 && false)
         {
            walkthroughbtn_h = new walkthroughbtn_mc();
            walkthroughbtn_h.x = -30;
            walkthroughbtn_h.y = 463;
            walkthroughbtn_h.pausebtn.addEventListener(MouseEvent.MOUSE_DOWN,PauseGame,false,0,true);
            addChild(walkthroughbtn_h);
         }
         addEventListener(Event.ENTER_FRAME,UpdateT,false,0,true);
         this.addEventListener(Event.REMOVED_FROM_STAGE,RemovedFromStage,false,0,true);
         main.stage.focus = main.stage;
         bonusCoverMC = new bonus_cover();
         if(main.bonusMode)
         {
            addChild(bonusCoverMC);
         }
      }
      
      internal function DestroyMe(param1:b2Body) : *
      {
         removeChild(param1.GetUserData());
         m_world.DestroyBody(param1);
      }
      
      internal function RemovedFromStage(param1:Event) : *
      {
         pausebtn_h.pausebtn.removeEventListener(MouseEvent.MOUSE_DOWN,PauseGame);
         removeEventListener(Event.ENTER_FRAME,UpdateT);
         this.removeEventListener(Event.REMOVED_FROM_STAGE,RemovedFromStage);
         removeEventListener(Event.ENTER_FRAME,Update);
      }
      
      public function GetBodyAtMouse(param1:Boolean = false) : b2Body
      {
         var _loc2_:b2AABB = null;
         var _loc3_:int = 0;
         var _loc4_:Array = null;
         var _loc5_:int = 0;
         var _loc6_:b2Body = null;
         var _loc7_:int = 0;
         var _loc8_:b2Shape = null;
         var _loc9_:Boolean = false;
         mousePVec.Set(mouseXWorld,mouseYWorld);
         _loc2_ = new b2AABB();
         _loc2_.lowerBound.Set(mouseXWorld - 0.001,mouseYWorld - 0.001);
         _loc2_.upperBound.Set(mouseXWorld + 0.001,mouseYWorld + 0.001);
         _loc3_ = 10;
         _loc4_ = new Array();
         _loc5_ = m_world.Query(_loc2_,_loc4_,_loc3_);
         _loc6_ = null;
         _loc7_ = 0;
         while(_loc7_ < _loc5_)
         {
            if(_loc4_[_loc7_].GetBody().IsStatic() == false || param1)
            {
               _loc8_ = _loc4_[_loc7_] as b2Shape;
               _loc9_ = _loc8_.TestPoint(_loc8_.GetBody().GetXForm(),mousePVec);
               if(_loc9_)
               {
                  _loc6_ = _loc8_.GetBody();
                  break;
               }
            }
            _loc7_++;
         }
         return _loc6_;
      }
      
      public function mgPressed(param1:*) : *
      {
         main.mgPressed(param1);
      }
      
      public function lvlComplete() : void
      {
         var _loc1_:b2Body = null;
         if(!lvlFailed && !lvlPassed)
         {
            _loc1_ = m_world.m_bodyList;
            while(_loc1_)
            {
               if(_loc1_.m_userData is Sprite)
               {
                  _loc1_.m_userData.icon.gotoAndStop(4);
               }
               _loc1_ = _loc1_.m_next;
            }
            lvlPassed = true;
            if(lvl == -1)
            {
               main.gameTime += lvlTime;
               lvlPassedmc = new custom_lvlpassed_mc();
               addChild(lvlPassedmc);
               lvlPassedmc.sharebtn.addEventListener(MouseEvent.CLICK,getCode,false,0,true);
               lvlPassedmc.retrybtn.addEventListener(MouseEvent.CLICK,RetryPressed);
               lvlPassedmc.editbtn.addEventListener(MouseEvent.CLICK,EditPressed);
            }
            else
            {
               if(main.bonusMode)
               {
                  main.UpdateBonusBeaten(lvl,clicksUsed);
               }
               else
               {
                  main.UpdateLevelBeaten(lvl,clicksUsed);
               }
               main.gameTime += lvlTime;
               lvlPassedmc = new lvlpassed_mc();
               addChild(lvlPassedmc);
               lvlPassedmc.lsbtn.addEventListener(MouseEvent.CLICK,lsPressed);
            }
            if(ticking)
            {
               cdSC.stop();
               ticking = false;
            }
         }
      }
      
      public function AddShape(param1:*) : *
      {
         var _loc2_:b2CircleDef = null;
         var _loc3_:b2PolygonDef = null;
         var _loc4_:b2Body = null;
         var _loc5_:b2BodyDef = null;
         trace("addshape");
         _loc5_ = new b2BodyDef();
         _loc5_.position.x = param1.x / 30;
         _loc5_.position.y = param1.y / 30;
         switch(param1.s.toString())
         {
            case "r":
               _loc3_ = new b2PolygonDef();
               _loc3_.SetAsBox(param1.w / 60,param1.h / 60);
               _loc3_.density = 1;
               _loc3_.friction = 0.5;
               _loc3_.restitution = 0.2;
               break;
            case "c":
               _loc2_ = new b2CircleDef();
               _loc2_.radius = param1.w / 60;
               _loc2_.density = 1;
               _loc2_.friction = 0.5;
               _loc2_.restitution = 0.2;
               break;
            case "t":
               _loc3_ = new b2PolygonDef();
               _loc3_.vertexCount = 3;
               _loc3_.vertices[0].Set(param1.w / 30 * 0.25,-(param1.h / 30) * 0.75);
               _loc3_.vertices[1].Set(param1.w / 30 * 0.25,param1.h / 30 * 0.25);
               _loc3_.vertices[2].Set(-(param1.w / 30) * 0.75,param1.h / 30 * 0.25);
               _loc3_.density = 1;
               _loc3_.friction = 0.5;
               _loc3_.restitution = 0.2;
         }
         _loc5_.userData = new MovieClip();
         _loc5_.userData.shape = new (getDefinitionByName(param1.s) as Class)();
         if(param1.d == 0)
         {
            _loc5_.userData.shape.gotoAndStop("f" + param1.t);
         }
         else
         {
            _loc5_.userData.shape.gotoAndStop(param1.t);
         }
         _loc5_.userData.shape.width = param1.w;
         _loc5_.userData.shape.height = param1.h;
         _loc5_.userData.addChild(_loc5_.userData.shape);
         _loc5_.userData.s = param1.copy();
         if(param1.t == "kill" || param1.t == "hardkill")
         {
            _loc5_.userData.icon = new (getDefinitionByName(main.artSet + "face_angry") as Class)();
         }
         else
         {
            _loc5_.userData.icon = new (getDefinitionByName(main.artSet + "face") as Class)();
         }
         if(param1.d != 0)
         {
            _loc5_.userData.icon.rotation = param1.d * 90 - 90;
            _loc5_.userData.addChild(_loc5_.userData.icon);
         }
         _loc5_.angle = param1.a / 180 * Math.PI;
         _loc4_ = m_world.CreateBody(_loc5_);
         if(param1.s == "c")
         {
            _loc4_.CreateShape(_loc2_);
         }
         else
         {
            _loc4_.CreateShape(_loc3_);
         }
         if(param1.d == 0)
         {
            _loc4_.PutToSleep();
         }
         else
         {
            _loc4_.SetMassFromShapes();
         }
         addChild(_loc5_.userData);
      }
      
      public function nextPressed(param1:MouseEvent) : *
      {
         main.NextLevel();
      }
      
      public function UpdateMouseWorld() : void
      {
         mouseXWorld = mouseX / 30;
         mouseYWorld = mouseY / 30;
      }
      
      internal function ExitSRN(param1:MouseEvent) : *
      {
         exitSRP.ybtn.removeEventListener(MouseEvent.CLICK,ExitSRY);
         exitSRP.nbtn.removeEventListener(MouseEvent.CLICK,ExitSRN);
         removeChild(exitSRP);
      }
      
      internal function ExitSRY(param1:MouseEvent) : *
      {
         exitSRP.ybtn.removeEventListener(MouseEvent.CLICK,ExitSRY);
         exitSRP.nbtn.removeEventListener(MouseEvent.CLICK,ExitSRN);
         removeChild(exitSRP);
         main.speedrun = false;
         main.MakeLevelSelector();
      }
   }
}

