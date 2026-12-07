class edu.colorado.phet.flashcommon.TabHandler
{
   var active;
   var common;
   var currentIndex;
   var debugMain;
   var entries;
   var handlerId;
   var lastHighlight;
   static var dummyText;
   static var HIGHLIGHT_NONE = "none";
   static var HIGHLIGHT_GLOBAL = "global";
   static var HIGHLIGHT_LOCAL = "local";
   static var handlerCount = 0;
   function TabHandler(main)
   {
      this.debugMain = main;
      this.handlerId = handlerCount++;
      this.common = _level0.common;
      if(main)
      {
         _level0.tabHandler = this;
         this.common.tabHandler = this;
      }
      if(this.handlerId == 0)
      {
         _root.tabIndex = 1;
         _root.tabEnabled = false;
         MovieClip.prototype.tabEnabled = false;
         dummyText = _root.createTextField("dummyTxt",9092,0,0,0,0);
         dummyText._visible = false;
         dummyText.type = "input";
         dummyText.tabIndex = 3524534;
         dummyText.tabEnabled = false;
      }
      this.active = false;
      this.entries = new Array();
      this.currentIndex = -1;
   }
   function debug(str)
   {
      _level0.debug(str);
   }
   function currentEntry()
   {
      return this.entries[this.currentIndex];
   }
   function currentControl()
   {
      return this.entries[this.currentIndex].control;
   }
   function insertEntry(entry, idx)
   {
      this.entries.splice(idx,0,entry);
      if(this.currentIndex >= idx)
      {
         this.currentIndex++;
      }
   }
   function addEntry(entry)
   {
      this.insertEntry(entry,this.entries.length);
   }
   function addAsWingButton(obj)
   {
      this.addEntry(edu.colorado.phet.flashcommon.TabEntry.createASwingEntry(obj));
      this.registerButton(obj.trigger_mc);
   }
   function addAsWingCheckBox(obj)
   {
      this.addEntry(edu.colorado.phet.flashcommon.TabEntry.createASwingEntry(obj));
      this.registerButton(obj.trigger_mc);
   }
   function insertControl(obj, idx, highlight)
   {
      this.entries.splice(idx,0,new edu.colorado.phet.flashcommon.TabEntry(obj,highlight));
      if(this.currentIndex >= idx)
      {
         this.currentIndex++;
      }
   }
   function addControl(obj, highlight)
   {
      this.insertControl(obj,this.entries.length,highlight);
   }
   function findIndex(obj)
   {
      var _loc2_ = 0;
      while(_loc2_ < this.entries.length)
      {
         if(this.entries[_loc2_].control == obj)
         {
            return _loc2_;
         }
         _loc2_ = _loc2_ + 1;
      }
      return -1;
   }
   function findEntryIndex(entry)
   {
      var _loc2_ = 0;
      while(_loc2_ < this.entries.length)
      {
         if(this.entries[_loc2_] == entry)
         {
            return _loc2_;
         }
         _loc2_ = _loc2_ + 1;
      }
      return -1;
   }
   function removeControl(obj)
   {
      var _loc2_ = this.findIndex(obj);
      if(_loc2_ == -1)
      {
         return undefined;
      }
      if(this.currentIndex == _loc2_)
      {
         if(this.entries.length > 1)
         {
            this.next();
         }
         else
         {
            this.removeFocus(this.currentEntry());
            this.reset();
         }
      }
      this.entries.splice(_loc2_,1);
      if(this.currentIndex >= _loc2_)
      {
         this.currentIndex--;
      }
   }
   function removeEntry(entry)
   {
      this.removeControl(entry.control);
   }
   function registerKey(obj, key, callback)
   {
      var _loc2_ = this.findIndex(obj);
      if(_loc2_ == -1)
      {
         this.debug("WARNING TabHandler: registerKey object is not found\n");
         return undefined;
      }
      this.entries[_loc2_].keys[key] = callback;
   }
   function registerButton(obj)
   {
      var _loc2_ = this.findIndex(obj);
      if(_loc2_ == -1)
      {
         return undefined;
      }
      this.entries[_loc2_].buttonlike = true;
   }
   function onKeyDown()
   {
      if(_level0.aswing_focusFrontHolderMC)
      {
         _level0.aswing_focusFrontHolderMC.removeMovieClip();
      }
      if(Key.getCode() == 9 || Key.getCode() == 106)
      {
         if(Key.isDown(16))
         {
            this.previous();
         }
         else
         {
            this.next();
         }
      }
      else if(this.active)
      {
         this.currentEntry().onKeyDown(Key.getCode());
      }
      if(Key.getCode() == 27)
      {
         this.onEscape();
      }
   }
   function onKeyUp()
   {
      this.currentEntry().onKeyUp(Key.getCode());
   }
   function addFocus(entry)
   {
      _level0.debug("TabHandler AddFocus() " + this.toString() + "\n");
      Selection.setFocus(entry.control);
      entry.control.addFocus();
      var _loc4_;
      var _loc7_;
      var _loc8_;
      var _loc5_;
      var _loc6_;
      switch(entry.highlight)
      {
         case HIGHLIGHT_GLOBAL:
            if(this.lastHighlight._parent !== undefined)
            {
               _level0.debug("WARNING: TabHandler addFocus encountered already existing lastHighlight\n");
               _level0.debug("Depth: " + String(this.lastHighlight._depth));
               this.lastHighlight.removeMovieClip();
               _level0.debug("!!!\n");
            }
            _loc7_ = _root.getNextHighestDepth();
            if(_loc7_ > 50000)
            {
               _loc7_ -= 724;
            }
            this.lastHighlight = _root.createEmptyMovieClip("lastHighlight",_loc7_);
            if(typeof entry.control == "movieclip")
            {
               _loc4_ = entry.control.getBounds(_root);
            }
            else if(typeof entry.control == "object")
            {
               _loc4_ = new Object();
               _loc8_ = entry.control._parent;
               _loc5_ = {x:entry.control._x,y:entry.control._y};
               _loc8_.localToGlobal(_loc5_);
               _loc4_.xMin = _loc5_.x;
               _loc4_.yMin = _loc5_.y;
               _loc5_ = {x:entry.control._x + entry.control._width,y:entry.control._y + entry.control._height};
               _loc8_.localToGlobal(_loc5_);
               _loc4_.xMax = _loc5_.x;
               _loc4_.yMax = _loc5_.y;
            }
            entry.drawHighlights(this.lastHighlight,_loc4_);
            break;
         case HIGHLIGHT_LOCAL:
            _loc6_ = MovieClip(entry.getHighlightObject());
            this.lastHighlight = _loc6_.createEmptyMovieClip("lastHighlight",_loc6_.getNextHighestDepth());
            _loc4_ = _loc6_.getBounds(_loc6_);
            entry.drawHighlights(this.lastHighlight,_loc4_);
         case HIGHLIGHT_NONE:
         default:
            return;
      }
   }
   function removeFocus(entry)
   {
      _level0.debug("TabHandler removeFocus() " + this.toString() + "\n");
      entry.control.removeFocus();
      Selection.setFocus(dummyText);
      if(entry.highlight != HIGHLIGHT_NONE)
      {
         this.lastHighlight.removeMovieClip();
      }
   }
   function setFocus(obj)
   {
      if(obj == this.currentControl())
      {
         return undefined;
      }
      var _loc2_ = this.findIndex(obj);
      if(_loc2_ == -1)
      {
         return undefined;
      }
      if(this.active)
      {
         this.removeFocus(this.currentEntry());
      }
      this.currentIndex = _loc2_;
      if(this.active)
      {
         this.addFocus(this.currentEntry());
      }
   }
   function next()
   {
      if(this.active)
      {
         this.removeFocus(this.currentEntry());
      }
      if(this.entries.length > 0)
      {
         this.active = true;
         this.currentIndex = (this.currentIndex + 1) % this.entries.length;
         this.addFocus(this.currentEntry());
      }
   }
   function previous()
   {
      if(this.active)
      {
         this.removeFocus(this.currentEntry());
      }
      if(this.entries.length > 0)
      {
         this.active = true;
         this.currentIndex = (this.currentIndex - 1 + this.entries.length) % this.entries.length;
         this.addFocus(this.currentEntry());
      }
   }
   function reset()
   {
      this.active = false;
      this.currentIndex = -1;
   }
   function onEscape()
   {
      if(this.active)
      {
         this.active = false;
         this.removeFocus(this.currentEntry());
      }
   }
   function onAddFocus()
   {
      _level0.debug("TabHandler onAddFocus() " + this.toString() + "\n");
      if(this.entries.length > 0 && this.active)
      {
         this.active = true;
         this.addFocus(this.currentEntry());
      }
   }
   function onRemoveFocus()
   {
      _level0.debug("TabHandler onRemoveFocus() " + this.toString() + "\n");
      if(this.active)
      {
         this.removeFocus(this.currentEntry());
      }
   }
   function giveMeFocus()
   {
      _level0.keyboardHandler.setTabHandler(this);
   }
   function aswingButtonPressed(src)
   {
      this.giveMeFocus();
   }
   function toString()
   {
      return "#" + String(this.handlerId) + " active:" + String(this.active) + " entries:" + String(this.entries.length);
   }
}
