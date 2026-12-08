package
{
   import flash.display.MovieClip;
   import flash.events.Event;
   import flash.events.MouseEvent;
   import flash.ui.Mouse;
   import flash.utils.getDefinitionByName;
   import flash.xml.*;
   
   public dynamic class LayoutEditor extends editor
   {
      
      internal var bgRef:int = 0;
      
      internal var nChars:String = "0123456789";
      
      internal var replacement:String;
      
      internal var selAo:Number = 0;
      
      internal var selStep:Number = 1;
      
      internal var sel:XML = <sel></sel>;
      
      internal var h:MovieClip;
      
      internal var bgA:Array = new Array("a","b","c","d","e","f","g","h","i","j","k","l","m","n","o");
      
      internal var selWo:Number = 50;
      
      internal var selHo:Number = 50;
      
      internal var selStepo:Number = 1;
      
      internal var shapePrev:MovieClip;
      
      internal var curChar:String;
      
      internal var main:Object;
      
      public function LayoutEditor(param1:Object)
      {
         super();
         main = param1;
         Array2Layout();
         init();
      }
      
      internal function bgClicked(param1:MouseEvent) : *
      {
         if(sel.s != "")
         {
            if(!(sel.s == "del" || sel.s == "cut" || sel.s == "copy"))
            {
               if(sel.t == "hardkill" && sel.d == 0)
               {
                  main.ShowMessage("Sorry!","You cannot use a fixed hard red shape.  It would make the level impossible to beat!");
               }
               else
               {
                  addShape(sel);
               }
            }
         }
      }
      
      internal function iconOut(param1:MouseEvent) : *
      {
         iconbtn.bg.gotoAndStop(1);
      }
      
      internal function getCode(param1:MouseEvent) : void
      {
         main.ShowMessage("Not yet...","You must beat this level before you can submit it.  Click \"Play\" to give it a go!");
      }
      
      internal function updateBoxes() : *
      {
         xBox.text = sel.x;
         yBox.text = sel.y;
         correctBox(wBox);
         correctBox(hBox);
         correctBox(stepBox);
         if(Number(wBox.text) < 0)
         {
            wBox.text = "25";
         }
         if(Number(hBox.text) < 0)
         {
            hBox.text = "25";
         }
         if(Number(stepBox.text) < 1)
         {
            stepBox.text = "1";
         }
         if(Number(aBox.text) >= 360)
         {
            aBox.text = (Number(aBox.text) - 360).toString();
         }
         else if(Number(aBox.text) < 0)
         {
            aBox.text = (Number(aBox.text) + 360).toString();
         }
         correctBox(aBox);
         sel.w = Number(wBox.text);
         if(sel.w != selWo)
         {
            selWo = sel.w;
            if(sel.s == "c")
            {
               hBox.text = sel.w;
            }
            redrawPreview();
         }
         sel.h = Number(hBox.text);
         if(sel.h != selHo)
         {
            selHo = sel.h;
            if(sel.s == "c")
            {
               wBox.text = sel.h.toString();
            }
            redrawPreview();
         }
         sel.a = Number(aBox.text);
         if(sel.a != selAo)
         {
            selAo = sel.a;
            redrawPreview();
         }
         selStep = Number(stepBox.text);
         if(selStep != selStepo)
         {
            selStepo = selStep;
            redrawPreview();
         }
      }
      
      internal function BgL(param1:MouseEvent) : *
      {
         if(bgRef == 0)
         {
            bgRef = bgA.length - 1;
         }
         else
         {
            var _loc3_:int = int(bgRef - 1);
            bgRef = _loc3_;
         }
         bg.gotoAndStop(bgA[bgRef]);
         main.customLevelXML.bg = bgA[bgRef];
      }
      
      internal function colPressed(param1:MouseEvent) : *
      {
         selcolblue.deselect();
         selcolgreen.deselect();
         selcolred.deselect();
         selcoldarkred.deselect();
         switch(param1.target.name)
         {
            case "selcolblue":
               sel.t = "neutral";
               selcolblue.select();
               break;
            case "selcolgreen":
               sel.t = "save";
               selcolgreen.select();
               break;
            case "selcolred":
               sel.t = "kill";
               selcolred.select();
               break;
            case "selcoldarkred":
               sel.t = "hardkill";
               selcoldarkred.select();
         }
         redrawPreview();
      }
      
      internal function redrawSH() : void
      {
         shapeHolder.removeChild(shapeHolder.hh);
         shapeHolder.hh = new MovieClip();
         shapeHolder.addChild(shapeHolder.hh);
         shapeHolder.mouseEnabled = false;
         Array2Layout();
         redrawPreview();
      }
      
      internal function BgR(param1:MouseEvent) : *
      {
         if(bgRef == bgA.length - 1)
         {
            bgRef = 0;
         }
         else
         {
            var _loc3_:int = int(bgRef + 1);
            bgRef = _loc3_;
         }
         bg.gotoAndStop(bgA[bgRef]);
         main.customLevelXML.bg = bgA[bgRef];
      }
      
      internal function leRemoved(param1:*) : *
      {
         bgbtns.l.removeEventListener(MouseEvent.CLICK,BgL);
         bgbtns.r.removeEventListener(MouseEvent.CLICK,BgR);
         selcolblue.removeEventListener(MouseEvent.CLICK,colPressed);
         selcolgreen.removeEventListener(MouseEvent.CLICK,colPressed);
         selcolred.removeEventListener(MouseEvent.CLICK,colPressed);
         selcoldarkred.removeEventListener(MouseEvent.CLICK,colPressed);
         selgravdown.removeEventListener(MouseEvent.CLICK,gravPressed);
         selgravup.removeEventListener(MouseEvent.CLICK,gravPressed);
         selgravleft.removeEventListener(MouseEvent.CLICK,gravPressed);
         selgravright.removeEventListener(MouseEvent.CLICK,gravPressed);
         selgravnone.removeEventListener(MouseEvent.CLICK,gravPressed);
         iconbtn.removeEventListener(MouseEvent.MOUSE_OVER,iconOver);
         iconbtn.removeEventListener(MouseEvent.MOUSE_OUT,iconOut);
         iconbtn.removeEventListener(MouseEvent.CLICK,iconPressed);
         btn_testStack.removeEventListener(MouseEvent.CLICK,TestStack);
         bg.removeEventListener(MouseEvent.CLICK,bgClicked);
         selr.removeEventListener(MouseEvent.CLICK,shapeSelected);
         selc.removeEventListener(MouseEvent.CLICK,shapeSelected);
         seldel.removeEventListener(MouseEvent.CLICK,shapeSelected);
         selcopy.removeEventListener(MouseEvent.CLICK,shapeSelected);
         selcut.removeEventListener(MouseEvent.CLICK,shapeSelected);
         btn_exit.removeEventListener(MouseEvent.CLICK,exit);
         btn_getCode.removeEventListener(MouseEvent.CLICK,getCode);
         btn_clear.removeEventListener(MouseEvent.CLICK,ClearPressed);
         removeEventListener(Event.ENTER_FRAME,enterFrame);
         wpm.p.removeEventListener(MouseEvent.CLICK,ppressed);
         wpm.m.removeEventListener(MouseEvent.CLICK,mpressed);
         hpm.p.removeEventListener(MouseEvent.CLICK,ppressed);
         hpm.m.removeEventListener(MouseEvent.CLICK,mpressed);
         apm.p.removeEventListener(MouseEvent.CLICK,ppressed);
         apm.m.removeEventListener(MouseEvent.CLICK,mpressed);
         steppm.p.removeEventListener(MouseEvent.CLICK,ppressed);
         steppm.m.removeEventListener(MouseEvent.CLICK,mpressed);
         removeEventListener(Event.REMOVED_FROM_STAGE,leRemoved);
         shapePrev.removeEventListener(Event.ENTER_FRAME,shapePrev.MoveShapePreview);
         Mouse.show();
      }
      
      internal function iconOver(param1:MouseEvent) : *
      {
         iconbtn.bg.gotoAndStop(2);
      }
      
      internal function TestStack(param1:*) : *
      {
         MovieClip(parent).PlayCustomLevel("l");
      }
      
      internal function correctBox(param1:Object) : *
      {
         var _loc2_:int = 0;
         replacement = "";
         _loc2_ = 0;
         while(_loc2_ < param1.text.length)
         {
            curChar = param1.text.charAt(_loc2_);
            if(nChars.indexOf(curChar) != -1)
            {
               replacement += curChar;
            }
            _loc2_++;
         }
         param1.text = replacement;
      }
      
      public function init() : *
      {
         main.lvlAttempts = 0;
         sel.s = "r";
         selr.select();
         sel.w = 50;
         sel.h = 50;
         sel.a = 0;
         sel.x = mouseX;
         sel.y = mouseY;
         sel.d = 0;
         selgravnone.select();
         sel.t = "neutral";
         selcolblue.select();
         sel.i = "face";
         shapePrev = new EShapePreview(sel,selStep);
         shapePrev.mouseEnabled = false;
         shapeHolder.addChild(shapePrev);
         shapeHolder.mouseEnabled = false;
         redrawPreview();
         wBox.text = sel.w.toString();
         hBox.text = sel.h.toString();
         aBox.text = sel.a.toString();
         stepBox.text = sel.step.toString();
         btn_testStack.addEventListener(MouseEvent.CLICK,TestStack,false,0,true);
         bg.addEventListener(MouseEvent.CLICK,bgClicked,false,0,true);
         bg.gotoAndStop(main.customLevelXML.bg);
         bgbtns.l.addEventListener(MouseEvent.CLICK,BgL,false,0,true);
         bgbtns.r.addEventListener(MouseEvent.CLICK,BgR,false,0,true);
         selcolblue.addEventListener(MouseEvent.CLICK,colPressed,false,0,true);
         selcolgreen.addEventListener(MouseEvent.CLICK,colPressed,false,0,true);
         selcolred.addEventListener(MouseEvent.CLICK,colPressed,false,0,true);
         selcoldarkred.addEventListener(MouseEvent.CLICK,colPressed,false,0,true);
         selgravdown.addEventListener(MouseEvent.CLICK,gravPressed,false,0,true);
         selgravup.addEventListener(MouseEvent.CLICK,gravPressed,false,0,true);
         selgravleft.addEventListener(MouseEvent.CLICK,gravPressed,false,0,true);
         selgravright.addEventListener(MouseEvent.CLICK,gravPressed,false,0,true);
         selgravnone.addEventListener(MouseEvent.CLICK,gravPressed,false,0,true);
         iconbtn.addEventListener(MouseEvent.MOUSE_OVER,iconOver,false,0,true);
         iconbtn.addEventListener(MouseEvent.MOUSE_OUT,iconOut,false,0,true);
         iconbtn.addEventListener(MouseEvent.CLICK,iconPressed,false,0,true);
         selr.addEventListener(MouseEvent.CLICK,shapeSelected,false,0,true);
         selc.addEventListener(MouseEvent.CLICK,shapeSelected,false,0,true);
         seldel.addEventListener(MouseEvent.CLICK,shapeSelected,false,0,true);
         selcopy.addEventListener(MouseEvent.CLICK,shapeSelected,false,0,true);
         selcut.addEventListener(MouseEvent.CLICK,shapeSelected,false,0,true);
         btn_exit.addEventListener(MouseEvent.CLICK,exit,false,0,true);
         btn_getCode.addEventListener(MouseEvent.CLICK,getCode,false,0,true);
         btn_clear.addEventListener(MouseEvent.CLICK,ClearPressed,false,0,true);
         this.addEventListener(Event.ENTER_FRAME,enterFrame,false,0,true);
         wpm.p.addEventListener(MouseEvent.CLICK,ppressed,false,0,true);
         wpm.m.addEventListener(MouseEvent.CLICK,mpressed,false,0,true);
         hpm.p.addEventListener(MouseEvent.CLICK,ppressed,false,0,true);
         hpm.m.addEventListener(MouseEvent.CLICK,mpressed,false,0,true);
         apm.p.addEventListener(MouseEvent.CLICK,ppressed,false,0,true);
         apm.m.addEventListener(MouseEvent.CLICK,mpressed,false,0,true);
         steppm.p.addEventListener(MouseEvent.CLICK,ppressed,false,0,true);
         steppm.m.addEventListener(MouseEvent.CLICK,mpressed,false,0,true);
         this.addEventListener(Event.REMOVED_FROM_STAGE,leRemoved,false,0,true);
      }
      
      internal function mpressed(param1:MouseEvent) : *
      {
         switch(param1.target.parent.name)
         {
            case "wpm":
               wBox.text = (Number(wBox.text) - 25).toString();
               break;
            case "hpm":
               hBox.text = (Number(hBox.text) - 25).toString();
               break;
            case "apm":
               aBox.text = (Number(aBox.text) - 45).toString();
               break;
            case "steppm":
               stepBox.text = (Number(stepBox.text) - 1).toString();
         }
      }
      
      internal function exit(param1:MouseEvent) : *
      {
         main.ReMakeMainMenu("l");
      }
      
      internal function ClearPressed(param1:MouseEvent) : *
      {
         main.ShowYesNo("Clear Level","Are you sure you want to delete this level?",main.ClearLevel);
      }
      
      internal function shapeClicked(param1:MouseEvent) : *
      {
         if(sel.s == "del")
         {
            delete main.customLevelXML.shapes.sel[param1.target.ref];
         }
         else if(sel.s == "copy")
         {
            sel = main.customLevelXML.shapes.sel[param1.target.ref].copy();
            UpdateBoxesFromSel();
         }
         else if(sel.s == "cut")
         {
            sel = main.customLevelXML.shapes.sel[param1.target.ref].copy();
            delete main.customLevelXML.shapes.sel[param1.target.ref];
            UpdateBoxesFromSel();
         }
         redrawSH();
      }
      
      internal function iconPressed(param1:MouseEvent) : *
      {
         if(iconbtn.currentFrame >= 2)
         {
            iconbtn.gotoAndStop(1);
         }
         else
         {
            iconbtn.gotoAndStop(iconbtn.currentFrame + 1);
         }
         if(iconbtn.currentFrame == 1)
         {
            sel.i = "face";
         }
         else if(iconbtn.currentFrame == 2)
         {
            sel.i = "bomb";
         }
         redrawPreview();
      }
      
      internal function enterFrame(param1:*) : *
      {
         if(main.popupActive)
         {
            Mouse.show();
            shapePrev.alpha = 0;
            shapePrev.h.mouseEnabled = false;
         }
         else
         {
            sel.x = shapePrev.h.x;
            sel.y = shapePrev.h.y;
            shapePrev.alpha = 0.5;
         }
         updateBoxes();
      }
      
      internal function shapeSelected(param1:MouseEvent) : *
      {
         selr.deselect();
         selc.deselect();
         seldel.deselect();
         selcut.deselect();
         selcopy.deselect();
         switch(param1.target.name)
         {
            case "selr":
               sel.s = "r";
               selr.select();
               break;
            case "selc":
               sel.s = "c";
               selc.select();
               hBox.text = wBox.text;
               break;
            case "seldel":
               sel.s = "del";
               seldel.select();
               if(!main.seenDeleteMsg)
               {
                  main.ShowMessage("The Delete Tool","Click on a shape to delete it.");
                  main.seenDeleteMsg = true;
               }
               break;
            case "selcut":
               sel.s = "cut";
               selcut.select();
               if(!main.seenCutMsg)
               {
                  main.ShowMessage("The Cut Tool","Click on a shape you have already placed to cut it out so you can edit or move it.");
                  main.seenCutMsg = true;
               }
               break;
            case "selcopy":
               sel.s = "copy";
               selcopy.select();
               if(!main.seenCopyMsg)
               {
                  main.ShowMessage("The Copy Tool","Click on a shape you have already placed to copy it.");
                  main.seenCopyMsg = true;
               }
         }
         redrawPreview();
      }
      
      internal function addShape(param1:XML, param2:Boolean = true, param3:int = 0) : *
      {
         h = new MovieClip();
         h.mouseChildren = false;
         h.shape = new (getDefinitionByName(param1.s) as Class)();
         if(param1.d == 0)
         {
            h.shape.gotoAndStop("f" + param1.t);
         }
         else
         {
            h.shape.gotoAndStop(param1.t);
         }
         if(param1.w < 25)
         {
            param1.w = 25;
            wBox.text = "25";
         }
         if(param1.h < 25)
         {
            param1.h = 25;
            hBox.text = "25";
         }
         h.shape.width = param1.w;
         h.shape.height = param1.h;
         h.x = param1.x;
         h.y = param1.y;
         h.shape.rotation = param1.a;
         h.shape.mouseChildren = false;
         h.addChild(h.shape);
         h.icon = new shape_icons();
         h.icon.gotoAndStop(param1.i);
         if(param1.d != 0)
         {
            h.icon.rotation = param1.d * 90 - 90;
            h.addChild(h.icon);
         }
         h.addEventListener(MouseEvent.CLICK,shapeClicked);
         if(param2)
         {
            main.customLevelXML.shapes.appendChild(param1.copy());
            h.ref = main.customLevelXML.shapes.sel.length() - 1;
         }
         else
         {
            h.ref = param3;
         }
         shapeHolder.hh.addChild(h);
      }
      
      internal function gravPressed(param1:MouseEvent) : *
      {
         trace(param1.target.name);
         selgravup.deselect();
         selgravdown.deselect();
         selgravleft.deselect();
         selgravright.deselect();
         selgravnone.deselect();
         switch(param1.target.name)
         {
            case "selgravup":
               sel.d = 3;
               selgravup.select();
               break;
            case "selgravdown":
               sel.d = 1;
               selgravdown.select();
               break;
            case "selgravleft":
               sel.d = 2;
               selgravleft.select();
               break;
            case "selgravright":
               sel.d = 4;
               selgravright.select();
               break;
            case "selgravnone":
               sel.d = 0;
               selgravnone.select();
         }
         redrawPreview();
      }
      
      internal function ppressed(param1:MouseEvent) : *
      {
         switch(param1.target.parent.name)
         {
            case "wpm":
               wBox.text = (Number(wBox.text) + 25).toString();
               break;
            case "hpm":
               hBox.text = (Number(hBox.text) + 25).toString();
               break;
            case "apm":
               aBox.text = (Number(aBox.text) + 45).toString();
               break;
            case "steppm":
               stepBox.text = (Number(stepBox.text) + 1).toString();
         }
      }
      
      internal function Array2Layout() : void
      {
         var _loc1_:XMLList = null;
         var _loc2_:int = 0;
         var _loc3_:XML = null;
         _loc1_ = main.customLevelXML.shapes.children();
         _loc2_ = 0;
         for each(_loc3_ in _loc1_)
         {
            addShape(_loc3_,false,_loc2_);
            _loc2_++;
         }
      }
      
      internal function redrawPreview() : *
      {
         shapeHolder.removeChild(shapePrev);
         shapePrev = new EShapePreview(sel,selStep);
         shapePrev.mouseEnabled = false;
         shapePrev.mouseChildren = false;
         shapeHolder.addChild(shapePrev);
      }
      
      internal function UpdateBoxesFromSel() : *
      {
         xBox.text = sel.x;
         yBox.text = sel.y;
         wBox.text = sel.w;
         hBox.text = sel.h;
         aBox.text = sel.a;
         selgravup.deselect();
         selgravdown.deselect();
         selgravleft.deselect();
         selgravright.deselect();
         selgravnone.deselect();
         switch(sel.d)
         {
            case 0:
               selgravnone.select();
               break;
            case 1:
               selgravdown.select();
               break;
            case 2:
               selgravleft.select();
               break;
            case 3:
               selgravup.select();
               break;
            case 4:
               selgravright.select();
         }
         selr.deselect();
         selc.deselect();
         switch(sel.s)
         {
            case "r":
               selr.select();
               break;
            case "c":
               selc.select();
         }
         selcolblue.deselect();
         selcolgreen.deselect();
         selcolred.deselect();
         selcoldarkred.deselect();
         switch(sel.t)
         {
            case "neutral":
               selcolblue.select();
               break;
            case "save":
               selcolgreen.select();
               break;
            case "kill":
               selcolred.select();
               break;
            case "hardkill":
               selcoldarkred.select();
         }
      }
   }
}

