package
{
   import flash.display.MovieClip;
   import flash.events.ContextMenuEvent;
   import flash.events.Event;
   import flash.events.MouseEvent;
   import flash.media.SoundChannel;
   import flash.net.SharedObject;
   import flash.net.URLRequest;
   import flash.net.navigateToURL;
   import flash.ui.ContextMenu;
   import flash.ui.ContextMenuItem;
   import flash.xml.*;
   import tgh.TGHServices;
   
   [SWF(width="640",height="480",backgroundColor="#ffffff",frameRate="40")]
   public dynamic class Main extends MovieClip
   {
      
      public static var aroot:Main;
      
      public var groupNames:Array = new Array("Easy","Medium","Hard","Nightmare");
      
      internal var gComp:MovieClip;
      
      internal var lvlSelector:MovieClip;
      
      internal var lvl:int = 1;
      
      public var SRTimes:Array = new Array();
      
      internal var seenCutMsg:Boolean = false;
      
      public var s_pass:sfx_pass;
      
      public var bonusMode:Boolean = false;
      
      internal var playLvl:MovieClip;
      
      internal var preloader:MovieClip;
      
      public var s_piano:sfx_piano;
      
      public var s_pop:sfx_pop;
      
      public var s_morse:sfx_morse;
      
      public var customLevelXML:XML = <level><title>untitled</title><author>anon</author><bg>a</bg><shapes></shapes></level>;
      
      internal var mochiLB:Boolean = false;
      
      public var justCompleted:String = "n";
      
      internal var lvlLoading:MovieClip;
      
      internal var codePopup:MovieClip;
      
      internal var lvlLoaded:Boolean = false;
      
      internal var seenCopyMsg:Boolean = false;
      
      public var popupActive:Boolean = false;
      
      internal var version:String = "cpmstar";
      
      public var speedrun:Boolean = false;
      
      internal var musicOn:Boolean = true;
      
      internal var artSet:String = "";
      
      public var SOName:String = "tgh-rr-f";
      
      public var clicksArray:Array = new Array();
      
      public var speedrunref:int;
      
      internal var musicSC:SoundChannel;
      
      internal var layoutEditor:MovieClip;
      
      internal var sfxOn:Boolean = true;
      
      public var s_fail:sfx_fail;
      
      public var customTitle:String = "";
      
      public var levels:XML;
      
      internal var mMenu:MovieClip;
      
      public var levelBeaten:int;
      
      internal var lvlAttempts:int = 0;
      
      internal var seenDeleteMsg:Boolean = false;
      
      internal var msgPopup:MovieClip;
      
      internal var tghcode:Boolean;
      
      public var s_russian:sfx_russian;
      
      public var bonusBeaten:Array = new Array();
      
      internal var gameTime:Number = 0;
      
      internal var queueEditor:MovieClip;
      
      public function Main()
      {
         super();
         addFrameScript(0,frame1,1,frame2,2,frame3);
         aroot = this;
         TGHServices.init(this);
         if(loaderInfo.url.indexOf("kongregate") <= -1)
         {
            init();
         }
      }
      
      public function CMPlayMusic(param1:ContextMenuEvent) : void
      {
         musicSC.stop();
         musicSC = s_piano.play(0,1);
      }
      
      public function MakePreloader(param1:Number) : *
      {
         if(version == "cpmstar")
         {
            preloader = new preloader_mc();
         }
         else
         {
            preloader = new preloader_mc_noad();
         }
         preloader.jump = param1;
         addChild(preloader);
      }
      
      public function EndPreloader() : *
      {
         removeChild(preloader);
         this.play();
      }
      
      public function MakeLevelSelector() : *
      {
         removeChild(playLvl);
         lvlSelector = new LevelSelector(this);
         addChild(lvlSelector);
         trace("jc " + justCompleted);
         if(justCompleted == "10")
         {
            ShowMessage("WELL DONE!","You have beaten 10 levels.  I shall now communicate to you in morse code.");
            musicSC.stop();
            musicSC = s_morse.play(0,1);
         }
         else if(justCompleted == "20")
         {
            ShowMessage("WELL DONE!","You have beaten 20 levels.  You have unlocked a set of alternative faces!  Click on \'Faces\' to use them.");
         }
         else if(justCompleted == "30")
         {
            ShowMessage("WELL DONE!","You have beaten 30 levels.  You have now unlocked the PAR feature.  Can you turn all of the levels gold by beating them on PAR?");
         }
         else if(justCompleted == "40")
         {
            ShowMessage("WELL DONE!","You\'ve beaten 40 level!  You have unlocked \'Bonus Mode\'.  Turn it on and see what happens!\n\nCan you unlock the final 5 levels?");
            musicSC.stop();
            musicSC = s_piano.play(0,1);
         }
         else if(justCompleted == "45")
         {
            ShowMessage("WOAH","You have beaten all the levels.  As a reward please enjoy this Russian broadcast.");
            musicSC.stop();
            musicSC = s_russian.play(0,1);
            musicSC.addEventListener(Event.SOUND_COMPLETE,musicbcomplete1);
         }
         else if(justCompleted == "bp")
         {
            ShowMessage("NICE!","You have unlocked 5 extra levels.  Good luck beating them :)");
            musicSC.stop();
            musicSC = s_piano.play(0,1);
         }
         justCompleted = "n";
      }
      
      public function CMGotoTGH(param1:ContextMenuEvent) : void
      {
         var _loc2_:URLRequest = null;
         _loc2_ = new URLRequest("http://www.thegamehomepage.com/");
         navigateToURL(_loc2_,"_blank");
      }
      
      public function ShowMessage(param1:String, param2:String) : *
      {
         var okPressed:Function = null;
         var mTitle:String = param1;
         var msg:String = param2;
         okPressed = function():*
         {
            popupActive = false;
            msgPopup.okbtn.removeEventListener(MouseEvent.CLICK,okPressed);
            removeChild(msgPopup);
         };
         popupActive = true;
         msgPopup = new MessagePopup(this,mTitle,msg);
         msgPopup.x = 320;
         msgPopup.y = 275;
         addChild(msgPopup);
         msgPopup.okbtn.addEventListener(MouseEvent.CLICK,okPressed);
      }
      
      public function NextLevel() : *
      {
         if(justCompleted != "n")
         {
            MakeLevelSelector();
         }
         else
         {
            removeChild(playLvl);
            if(speedrun && lvl % 10 == 0)
            {
               gameTime = Math.round(gameTime * 1000) / 1000;
               lvlSelector = new LevelSelector(this);
               addChild(lvlSelector);
               if(gameTime < SRTimes[speedrunref])
               {
                  SRTimes[speedrunref] = gameTime;
                  UpdateSRTime();
                  ShowMessage("Speedrun Complete","You beat the " + groupNames[speedrunref] + " speedrun in " + toMins(gameTime) + " minutes.  That\'s your new personal best!");
                  lvlSelector.UpdateGroups();
               }
               else
               {
                  ShowMessage("Speedrun Complete","You beat the " + groupNames[speedrunref] + " speedrun in " + toMins(gameTime) + " minutes.  Not bad but it didn\'t beat your best time of " + toMins(SRTimes[speedrunref]) + ".");
               }
            }
            else if(lvl == 40)
            {
               lvlSelector = new LevelSelector(this);
               addChild(lvlSelector);
               ShowMessage("Message","That\'s the last stack! :D");
            }
            else
            {
               var _loc2_:int = int(lvl + 1);
               lvl = _loc2_;
               MakePlayLevel();
            }
         }
      }
      
      public function cancelPressed(param1:MouseEvent) : *
      {
         popupActive = false;
         codePopup.cancelbtn.removeEventListener(MouseEvent.CLICK,cancelPressed);
         removeChild(codePopup);
      }
      
      public function CustomLevelLoaded(param1:XML) : *
      {
         customLevelXML = param1;
         lvlLoading.lvltitle.text = param1.title;
         lvlLoading.lvlauthor.text = "A level by " + param1.author;
         lvlLoaded = true;
         lvlLoading.gotoAndStop(2);
      }
      
      internal function PlayLoadedCustomLevel(param1:MouseEvent) : *
      {
         if(lvlLoaded)
         {
            MakePlayLevel();
         }
      }
      
      internal function frame1() : *
      {
         stop();
      }
      
      internal function frame3() : *
      {
         AssetsLoaded();
         stop();
      }
      
      public function EditThisLevel() : *
      {
         removeChild(playLvl);
         MakeLayoutEditor();
      }
      
      public function MakeLayoutEditor(param1:String = "n") : void
      {
         if(param1 == "ls")
         {
            removeChild(lvlSelector);
         }
         layoutEditor = new LayoutEditor(this);
         addChild(layoutEditor);
      }
      
      internal function mmPlayPressed(param1:*) : *
      {
         removeChild(mMenu);
         lvlSelector = new LevelSelector(this);
         addChild(lvlSelector);
      }
      
      public function PlayCustomLevel(param1:String = "n") : *
      {
         lvl = -1;
         if(param1 == "l")
         {
            removeChild(layoutEditor);
         }
         playLvl = new PlayLevel(this,-1);
         addChild(playLvl);
      }
      
      public function MakePlayLevel(param1:Boolean = false) : *
      {
         if(param1)
         {
            removeChild(lvlSelector);
         }
         playLvl = new PlayLevel(this,lvl);
         addChild(playLvl);
      }
      
      internal function mmRemoved(param1:*) : *
      {
         mMenu.playbtn.removeEventListener(MouseEvent.CLICK,mmPlayPressed);
         mMenu.lebtn.removeEventListener(MouseEvent.CLICK,mmLEPressed);
         mMenu.mgbtn.removeEventListener(MouseEvent.CLICK,mgPressed);
         mMenu.tghbtn.removeEventListener(MouseEvent.CLICK,mgPressed);
         mMenu.atysbtn.removeEventListener(MouseEvent.CLICK,atysPressed);
         mMenu.removeEventListener(Event.REMOVED_FROM_STAGE,mmRemoved);
      }
      
      internal function frame2() : *
      {
      }
      
      public function ShowCode(param1:String = "n") : void
      {
         var submitPressed:Function = null;
         var calledFrom:String = param1;
         submitPressed = function():*
         {
            codePopup.submitbtn.removeEventListener(MouseEvent.CLICK,submitPressed);
            customLevelXML.title = codePopup.titleBox.text;
            customLevelXML.author = codePopup.authorBox.text;
            codePopup.gotoAndStop(2);
            TGHServices.SaveLevel(customLevelXML);
            trace(customLevelXML);
         };
         popupActive = true;
         codePopup = new code_popup();
         codePopup.x = 320;
         codePopup.y = 275;
         addChild(codePopup);
         codePopup.titleBox.text = customLevelXML.title;
         codePopup.authorBox.text = customLevelXML.author;
         codePopup.submitbtn.addEventListener(MouseEvent.CLICK,submitPressed);
         codePopup.cancelbtn.addEventListener(MouseEvent.CLICK,cancelPressed);
      }
      
      public function ReMakeMainMenu(param1:String = "p") : *
      {
         if(param1 == "q")
         {
            removeChild(queueEditor);
         }
         else if(param1 == "l")
         {
            removeChild(layoutEditor);
         }
         else if(param1 == "ls")
         {
            removeChild(lvlSelector);
         }
         else if(param1 == "p")
         {
            removeChild(playLvl);
         }
         MakeMainMenu();
      }
      
      internal function mmLEPressed(param1:*) : *
      {
         removeChild(mMenu);
         MakeLayoutEditor();
      }
      
      public function MakeContextMenu() : *
      {
         var _loc1_:ContextMenu = null;
         var _loc2_:ContextMenuItem = null;
         var _loc3_:ContextMenuItem = null;
         var _loc4_:ContextMenuItem = null;
         var _loc5_:ContextMenuItem = null;
         var _loc6_:ContextMenuItem = null;
         var _loc7_:ContextMenuItem = null;
         _loc1_ = new ContextMenu();
         _loc1_.hideBuiltInItems();
         _loc1_.builtInItems.quality = true;
         _loc2_ = new ContextMenuItem("Stop Music");
         _loc2_.addEventListener(ContextMenuEvent.MENU_ITEM_SELECT,CMStopMusic);
         _loc3_ = new ContextMenuItem("Play Music");
         _loc3_.addEventListener(ContextMenuEvent.MENU_ITEM_SELECT,CMPlayMusic);
         _loc4_ = new ContextMenuItem("SFX On");
         _loc4_.addEventListener(ContextMenuEvent.MENU_ITEM_SELECT,CMSfxOn);
         _loc5_ = new ContextMenuItem("SFX Off");
         _loc5_.addEventListener(ContextMenuEvent.MENU_ITEM_SELECT,CMSfxOff);
         _loc6_ = new ContextMenuItem("Contact Author");
         _loc6_.addEventListener(ContextMenuEvent.MENU_ITEM_SELECT,GotoContact);
         _loc7_ = new ContextMenuItem("More Fun Games");
         _loc7_.addEventListener(ContextMenuEvent.MENU_ITEM_SELECT,CMGotoTGH);
         _loc1_.customItems.push(_loc2_,_loc3_,_loc5_,_loc4_,_loc7_,_loc6_);
         this.contextMenu = _loc1_;
      }
      
      public function atysPressed(param1:MouseEvent) : *
      {
         var _loc2_:String = null;
         var _loc3_:URLRequest = null;
         _loc2_ = "http://www.thegamehomepage.com/freesitecontent/";
         _loc3_ = new URLRequest(_loc2_);
         navigateToURL(_loc3_,"_blank");
      }
      
      internal function UpdateLevelBeaten(param1:int, param2:int) : *
      {
         var _loc3_:SharedObject = null;
         if(param1 > levelBeaten)
         {
            if(param1 == 10)
            {
               justCompleted = "10";
            }
            else if(param1 == 20)
            {
               justCompleted = "20";
            }
            else if(param1 == 30)
            {
               justCompleted = "30";
            }
            else if(param1 == 40)
            {
               justCompleted = "40";
            }
            else if(param1 == 45)
            {
               justCompleted = "45";
            }
            levelBeaten = param1;
         }
         if(param2 < clicksArray[param1 - 1])
         {
            if(clicksArray[param1 - 1] > levels.child("level")[param1 - 1].child("par") && param2 <= levels.child("level")[param1 - 1].child("par"))
            {
               clicksArray[param1 - 1] = param2;
               CheckIfShouldUnlockBonusLevels();
            }
            clicksArray[param1 - 1] = param2;
         }
         _loc3_ = SharedObject.getLocal(SOName);
         _loc3_.data.levelBeaten = levelBeaten;
         _loc3_.data.bonusBeaten = bonusBeaten;
         _loc3_.data.clicksArray = clicksArray;
         _loc3_.data.SRTimes = SRTimes;
         _loc3_.flush();
      }
      
      public function MakeMainMenu() : *
      {
         lvl = 1;
         gameTime = 0;
         mMenu = new mm_mc();
         addChild(mMenu);
         mMenu.playbtn.addEventListener(MouseEvent.CLICK,mmPlayPressed,false,0,true);
         mMenu.lebtn.addEventListener(MouseEvent.CLICK,mmLEPressed,false,0,true);
         mMenu.mgbtn.addEventListener(MouseEvent.CLICK,mgPressed,false,0,true);
         mMenu.tghbtn.addEventListener(MouseEvent.CLICK,mgPressed,false,0,true);
         mMenu.atysbtn.addEventListener(MouseEvent.CLICK,atysPressed,false,0,true);
         mMenu.link_btn.addEventListener(MouseEvent.CLICK,mgPressed,false,0,true);
         mMenu.contact_btn.addEventListener(MouseEvent.CLICK,GotoContact,false,0,true);
         mMenu.incompetech_btn.addEventListener(MouseEvent.CLICK,GotoIncompetech,false,0,true);
         mMenu.addEventListener(Event.REMOVED_FROM_STAGE,mmRemoved,false,0,true);
      }
      
      public function CMSfxOn(param1:ContextMenuEvent) : void
      {
         sfxOn = true;
      }
      
      public function init() : *
      {
         var _loc1_:Object = null;
         var _loc2_:Number = NaN;
         _loc1_ = new Levels();
         levels = _loc1_.levels;
         LoadProgress();
         _loc2_ = 0.5;
         if(root.loaderInfo.parameters.tghcode)
         {
            _loc2_ = 1;
         }
         MakePreloader(_loc2_);
         MochiBot.track(this,"f14f505a");
      }
      
      internal function CheckIfShouldUnlockBonusLevels() : *
      {
         var _loc1_:int = 0;
         var _loc2_:int = 0;
         var _loc3_:int = 0;
         _loc1_ = 0;
         _loc2_ = 0;
         _loc3_ = 0;
         while(_loc3_ < 45)
         {
            if(bonusBeaten[_loc3_] == 1)
            {
               _loc1_++;
            }
            if(clicksArray[_loc3_] <= levels.child("level")[_loc3_].child("par"))
            {
               _loc2_++;
            }
            _loc3_++;
         }
         if(_loc1_ == 40 && _loc2_ == 40)
         {
            justCompleted = "bp";
         }
      }
      
      internal function UpdateBonusBeaten(param1:int, param2:int) : *
      {
         var _loc3_:SharedObject = null;
         if(bonusBeaten[param1 - 1] == 0)
         {
            bonusBeaten[param1 - 1] = 1;
            CheckIfShouldUnlockBonusLevels();
         }
         bonusBeaten[param1 - 1] = 1;
         if(param2 < clicksArray[param1 - 1])
         {
            if(clicksArray[param1 - 1] > levels.child("level")[param1 - 1].child("par") && param2 <= levels.child("level")[param1 - 1].child("par"))
            {
               clicksArray[param1 - 1] = param2;
               CheckIfShouldUnlockBonusLevels();
            }
            clicksArray[param1 - 1] = param2;
         }
         _loc3_ = SharedObject.getLocal(SOName);
         _loc3_.data.bonusBeaten = bonusBeaten;
         _loc3_.data.clicksArray = clicksArray;
         _loc3_.flush();
      }
      
      public function GotoContact(param1:Event) : void
      {
         var _loc2_:URLRequest = null;
         _loc2_ = new URLRequest("http://forums.thegamehomepage.com/sendmessage.php");
         navigateToURL(_loc2_,"_blank");
      }
      
      public function CMToggleSfx(param1:ContextMenuEvent) : void
      {
         if(sfxOn)
         {
            sfxOn = false;
         }
         else
         {
            sfxOn = true;
         }
         trace("sfx " + sfxOn);
      }
      
      internal function LoadProgress() : *
      {
         var _loc1_:SharedObject = null;
         var _loc2_:int = 0;
         _loc1_ = SharedObject.getLocal(SOName);
         if(_loc1_.data.levelBeaten == undefined)
         {
            levelBeaten = 0;
            _loc2_ = 0;
            while(_loc2_ < 45)
            {
               bonusBeaten[_loc2_] = 0;
               clicksArray[_loc2_] = 999;
               _loc2_++;
            }
         }
         else
         {
            levelBeaten = _loc1_.data.levelBeaten;
            bonusBeaten = _loc1_.data.bonusBeaten;
            clicksArray = _loc1_.data.clicksArray;
         }
      }
      
      internal function mgPressed(param1:MouseEvent) : *
      {
         var _loc2_:String = null;
         var _loc3_:URLRequest = null;
         _loc2_ = "http://www.thegamehomepage.com/";
         _loc3_ = new URLRequest(_loc2_);
         navigateToURL(_loc3_,"_blank");
      }
      
      internal function ClearLevel() : *
      {
         customLevelXML = <level><title>untitled</title><author>anon</author><bg>a</bg><shapes></shapes></level>;
         removeChild(layoutEditor);
         layoutEditor = new LayoutEditor(this);
         addChild(layoutEditor);
      }
      
      public function toMins(param1:Number) : *
      {
         if(param1 % 60 < 10)
         {
            return Math.floor(param1 / 60).toString() + ":0" + (Math.floor(param1 % 60 * 1) / 1).toString();
         }
         return Math.floor(param1 / 60).toString() + ":" + (Math.floor(param1 % 60 * 1) / 1).toString();
      }
      
      public function AssetsLoaded() : *
      {
         s_piano = new sfx_piano();
         s_morse = new sfx_morse();
         s_russian = new sfx_russian();
         s_pass = new sfx_pass();
         s_fail = new sfx_fail();
         s_pop = new sfx_pop();
         musicOn = true;
         MakeContextMenu();
         if(root.loaderInfo.parameters.tghcode)
         {
            lvl = -1;
            TGHServices.GetLevel(root.loaderInfo.parameters.tghcode);
            lvlLoading = new loading_level();
            addChild(lvlLoading);
            lvlLoading.playbtn.addEventListener(MouseEvent.CLICK,PlayLoadedCustomLevel,false,0,true);
         }
         else
         {
            MakeMainMenu();
            musicSC = s_piano.play(0,1);
            ShowMessage("Welcome to Red Remover","You can turn off the music and SFX in the right click menu.");
         }
      }
      
      public function CMSfxOff(param1:ContextMenuEvent) : void
      {
         sfxOn = false;
      }
      
      public function WalkthroughPressed(param1:MouseEvent) : *
      {
         var _loc2_:String = null;
         var _loc3_:URLRequest = null;
         _loc2_ = "http://forums.thegamehomepage.com/walkthroughs/35340-red-remover-walkthrough.html";
         _loc3_ = new URLRequest(_loc2_);
         navigateToURL(_loc3_,"_blank");
      }
      
      public function GotoIncompetech(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = null;
         _loc2_ = new URLRequest("http://www.incompetech.com/");
         navigateToURL(_loc2_,"_blank");
      }
      
      public function CustomLevelSaved(param1:*) : *
      {
         var okChars:String = null;
         var curTitle:String = null;
         var replacement:String = null;
         var curChar:String = null;
         var i:int = 0;
         var okPressed:Function = null;
         var lid:* = param1;
         okPressed = function():*
         {
            popupActive = false;
            codePopup.okbtn.removeEventListener(MouseEvent.CLICK,okPressed);
            removeChild(codePopup);
         };
         okChars = " 0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
         curTitle = customLevelXML.title;
         replacement = "";
         i = 0;
         while(i < curTitle.length)
         {
            curChar = curTitle.charAt(i);
            if(okChars.indexOf(curChar) != -1 && i <= 30)
            {
               if(curChar == " ")
               {
                  replacement += "-";
               }
               else
               {
                  replacement += curChar;
               }
            }
            i++;
         }
         if(replacement == "")
         {
            replacement = "untitled";
         }
         codePopup.urlt = "http://www.thegamehomepage.com/play/red-remover/" + replacement + "/" + lid;
         codePopup.gotoAndStop(3);
         codePopup.okbtn.addEventListener(MouseEvent.CLICK,okPressed);
      }
      
      public function musicbcomplete1(param1:Event) : *
      {
         musicSC = s_piano.play(0,1);
      }
      
      public function musicbcomplete3(param1:Event) : *
      {
      }
      
      public function musicbcomplete2(param1:Event) : *
      {
      }
      
      public function ShowYesNo(param1:String, param2:String, param3:Function) : *
      {
         var yesPressed:Function = null;
         var noPressed:Function = null;
         var mTitle:String = param1;
         var msg:String = param2;
         var yesFunction:Function = param3;
         yesPressed = function():*
         {
            trace("YES");
            popupActive = false;
            msgPopup.yes_btn.removeEventListener(MouseEvent.CLICK,yesPressed);
            msgPopup.no_btn.removeEventListener(MouseEvent.CLICK,noPressed);
            removeChild(msgPopup);
            yesFunction();
         };
         noPressed = function():*
         {
            trace("NO");
            popupActive = false;
            msgPopup.yes_btn.removeEventListener(MouseEvent.CLICK,yesPressed);
            msgPopup.no_btn.removeEventListener(MouseEvent.CLICK,noPressed);
            removeChild(msgPopup);
         };
         popupActive = true;
         msgPopup = new YesNoPopup(this,mTitle,msg);
         msgPopup.x = 320;
         msgPopup.y = 275;
         addChild(msgPopup);
         msgPopup.yes_btn.addEventListener(MouseEvent.CLICK,yesPressed,false,0,true);
         msgPopup.no_btn.addEventListener(MouseEvent.CLICK,noPressed,false,0,true);
      }
      
      public function musicbcomplete4(param1:Event) : *
      {
      }
      
      public function RetryLevel() : *
      {
         removeChild(playLvl);
         MakePlayLevel();
      }
      
      public function CMStopMusic(param1:ContextMenuEvent) : void
      {
         musicSC.stop();
      }
      
      internal function UpdateSRTime() : *
      {
         var _loc1_:SharedObject = null;
         _loc1_ = SharedObject.getLocal(SOName);
         _loc1_.data.SRTimes = SRTimes;
         _loc1_.flush();
      }
   }
}

