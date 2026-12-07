package
{
   import flash.events.Event;
   import flash.events.MouseEvent;
   import flash.net.URLRequest;
   import flash.net.navigateToURL;
   
   public dynamic class LevelSelector extends level_selector
   {
      
      internal var tot_levels:int = 40;
      
      internal var main:Object;
      
      public function LevelSelector(param1:Object)
      {
         super();
         main = param1;
         init();
      }
      
      internal function UpdateGroups() : *
      {
         if(main.levelBeaten >= 10)
         {
            morse_mc.gotoAndStop(2);
            morse_mc.addEventListener(MouseEvent.CLICK,MorsePressed,false,0,true);
         }
         if(main.levelBeaten >= 20)
         {
            if(main.artSet == "alt_")
            {
               faces_mc.gotoAndStop(3);
            }
            else
            {
               faces_mc.gotoAndStop(2);
            }
            faces_mc.addEventListener(MouseEvent.CLICK,FacesPressed,false,0,true);
         }
         if(main.levelBeaten >= 45)
         {
            russian_mc.gotoAndStop(2);
            russian_mc.addEventListener(MouseEvent.CLICK,RussianPressed,false,0,true);
         }
         if(main.levelBeaten >= 40)
         {
            if(main.bonusMode)
            {
               bonusmode_mc.gotoAndStop(3);
            }
            else
            {
               bonusmode_mc.gotoAndStop(2);
            }
            bonusmode_mc.addEventListener(MouseEvent.CLICK,BonusModePressed,false,0,true);
         }
      }
      
      internal function MoreLevelsPressed(param1:MouseEvent) : *
      {
         var _loc2_:String = null;
         var _loc3_:URLRequest = null;
         _loc2_ = "http://forums.thegamehomepage.com/red-remover-levels/";
         _loc3_ = new URLRequest(_loc2_);
         navigateToURL(_loc3_,"_blank");
      }
      
      internal function myoPressed(param1:MouseEvent) : *
      {
         main.MakeLayoutEditor("ls");
      }
      
      internal function srOut(param1:MouseEvent) : *
      {
         param1.target.gotoAndStop(2);
      }
      
      internal function MorsePressed(param1:MouseEvent) : *
      {
         main.musicSC = main.s_morse.play(0,1);
      }
      
      internal function srPressed(param1:MouseEvent) : *
      {
         main.lvl = 1 + 10 * param1.target.ref;
         main.speedrunref = param1.target.ref;
         main.speedrun = true;
         main.gameTime = 0;
         main.MakePlayLevel(true);
      }
      
      internal function mOver(param1:MouseEvent) : *
      {
         param1.target.bg.gotoAndStop(param1.target.stat + "over");
         lvltitle.text = main.levels.child("level")[param1.target.i - 1].child("title");
         if(main.clicksArray[param1.target.i - 1] < 999 && main.levelBeaten > 30)
         {
            lvlsubtitle.text = "Clicks=" + main.clicksArray[param1.target.i - 1] + "  Par=" + main.levels.child("level")[param1.target.i - 1].child("par");
         }
      }
      
      internal function mPressed(param1:MouseEvent) : *
      {
         if(param1.target.stat == "extralocked")
         {
            main.ShowMessage("Locked","Beat 40 levels on PAR and in Bonus Mode to unlock.");
         }
         else
         {
            main.lvl = param1.target.i;
            main.MakePlayLevel(true);
         }
      }
      
      internal function init() : *
      {
         var _loc1_:int = 0;
         var _loc2_:int = 0;
         var _loc3_:int = 0;
         var _loc5_:Object = null;
         var _loc6_:int = 0;
         var _loc7_:int = 0;
         trace(main.groupNames[0]);
         UpdateGroups();
         _loc6_ = 0;
         _loc7_ = 0;
         _loc1_ = 1;
         while(_loc1_ <= tot_levels)
         {
            _loc2_ = 0;
            _loc3_ = _loc1_ - _loc2_;
            _loc5_ = this["m" + _loc3_];
            _loc5_.mouseChildren = false;
            if(_loc1_ > main.levelBeaten + 1)
            {
               _loc5_.i = -1;
               _loc5_.stat = "na";
               _loc5_.n.text = "";
               _loc5_.bg.gotoAndStop("locked");
            }
            else
            {
               _loc5_.i = _loc1_;
               _loc5_.n.text = _loc1_.toString();
               _loc5_.addEventListener(MouseEvent.CLICK,mPressed,false,0,true);
               _loc5_.addEventListener(MouseEvent.MOUSE_OVER,mOver,false,0,true);
               _loc5_.addEventListener(MouseEvent.MOUSE_OUT,mOut,false,0,true);
               _loc5_.stat = "";
               if(main.levelBeaten >= 30 && main.clicksArray[_loc1_ - 1] <= main.levels.child("level")[_loc1_ - 1].child("par"))
               {
                  _loc5_.stat += "par";
                  _loc7_++;
               }
               if(main.bonusBeaten[_loc1_ - 1] == 1)
               {
                  _loc5_.stat += "bonus";
                  _loc6_++;
               }
               if(_loc5_.stat == "")
               {
                  if(main.levelBeaten == _loc1_ - 1)
                  {
                     _loc5_.stat = "open";
                  }
                  else
                  {
                     _loc5_.stat = "beaten";
                  }
               }
               _loc5_.bg.gotoAndStop(_loc5_.stat);
            }
            _loc1_++;
         }
         _loc1_ = 41;
         while(_loc1_ <= 45)
         {
            _loc3_ = _loc1_ - _loc2_;
            _loc5_ = this["m" + _loc3_];
            _loc5_.mouseChildren = false;
            if(_loc6_ >= 40 && _loc7_ >= 40)
            {
               if(_loc1_ > main.levelBeaten + 1)
               {
                  _loc5_.i = -1;
                  _loc5_.stat = "locked";
                  _loc5_.n.text = "";
                  _loc5_.bg.gotoAndStop("locked");
               }
               else
               {
                  _loc5_.i = _loc1_;
                  _loc5_.n.text = _loc1_.toString();
                  _loc5_.addEventListener(MouseEvent.CLICK,mPressed,false,0,true);
                  _loc5_.addEventListener(MouseEvent.MOUSE_OVER,mOver,false,0,true);
                  _loc5_.addEventListener(MouseEvent.MOUSE_OUT,mOut,false,0,true);
                  _loc5_.stat = "";
                  if(main.clicksArray[_loc1_ - 1] <= main.levels.child("level")[_loc1_ - 1].child("par"))
                  {
                     _loc5_.stat += "par";
                  }
                  if(main.bonusBeaten[_loc1_ - 1] == 1)
                  {
                     _loc5_.stat += "bonus";
                  }
                  if(_loc5_.stat == "")
                  {
                     if(main.levelBeaten == _loc1_ - 1)
                     {
                        _loc5_.stat = "open";
                     }
                     else
                     {
                        _loc5_.stat = "beaten";
                     }
                  }
                  _loc5_.bg.gotoAndStop(_loc5_.stat);
               }
            }
            else
            {
               _loc5_.i = -1;
               _loc5_.stat = "extralocked";
               _loc5_.n.text = "?";
               _loc5_.bg.gotoAndStop("extralocked");
               _loc5_.addEventListener(MouseEvent.CLICK,mPressed,false,0,true);
               _loc5_.addEventListener(MouseEvent.MOUSE_OVER,mOver,false,0,true);
               _loc5_.addEventListener(MouseEvent.MOUSE_OUT,mOut,false,0,true);
            }
            _loc1_++;
         }
         btn_exit.addEventListener(MouseEvent.CLICK,exit,false,0,true);
         makeyourown_btn.addEventListener(MouseEvent.CLICK,myoPressed,false,0,true);
         ml_btn.addEventListener(MouseEvent.CLICK,MoreLevelsPressed,false,0,true);
         walkthrough_btn.addEventListener(MouseEvent.CLICK,main.WalkthroughPressed,false,0,true);
         this.addEventListener(Event.REMOVED_FROM_STAGE,pqRemoved,false,0,true);
      }
      
      internal function pqRemoved(param1:*) : *
      {
         btn_exit.removeEventListener(MouseEvent.CLICK,exit);
         this.removeEventListener(Event.REMOVED_FROM_STAGE,pqRemoved);
      }
      
      internal function RussianPressed(param1:MouseEvent) : *
      {
         main.musicSC = main.s_russian.play(0,1);
      }
      
      internal function exit(param1:MouseEvent) : *
      {
         main.ReMakeMainMenu("ls");
      }
      
      internal function BonusModePressed(param1:MouseEvent) : *
      {
         if(main.bonusMode)
         {
            main.bonusMode = false;
            bonusmode_mc.gotoAndStop(2);
         }
         else
         {
            main.bonusMode = true;
            bonusmode_mc.gotoAndStop(3);
         }
      }
      
      internal function mOut(param1:MouseEvent) : *
      {
         param1.target.bg.gotoAndStop(param1.target.stat);
         lvltitle.text = "";
         lvlsubtitle.text = "";
      }
      
      internal function FacesPressed(param1:MouseEvent) : *
      {
         if(main.artSet == "alt_")
         {
            main.artSet = "";
            faces_mc.gotoAndStop(2);
         }
         else
         {
            main.artSet = "alt_";
            faces_mc.gotoAndStop(3);
         }
      }
      
      internal function srOver(param1:MouseEvent) : *
      {
         param1.target.gotoAndStop(3);
      }
   }
}

