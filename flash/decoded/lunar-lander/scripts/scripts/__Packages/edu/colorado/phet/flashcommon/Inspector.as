class edu.colorado.phet.flashcommon.Inspector
{
   var common;
   var hits;
   var inputText;
   var mc;
   function Inspector()
   {
      this.mc = _level0.createEmptyMovieClip("inspector",105849);
      this.common = _level0.common;
      Key.addListener(this);
      _level0.inspector = this;
      _level0.inspect = this.inspect;
      _level0.upLevel = this.upLevel;
      this.mc._x = 150;
      this.mc.beginFill(16777215);
      this.mc._alpha = 50;
      this.mc.moveTo(0,0);
      this.mc.lineTo(200,0);
      this.mc.lineTo(200,50);
      this.mc.lineTo(0,50);
      this.mc.endFill();
      this.mc._visible = false;
      this.hits = this.mc.createEmptyMovieClip("hits",0);
      this.hits.beginFill(16777215);
      this.hits.moveTo(0,40);
      this.hits.lineTo(200,40);
      this.hits.lineTo(200,50);
      this.hits.lineTo(0,50);
      this.hits.endFill();
      this.hits.onPress = function()
      {
         var _loc1_;
         var _loc15_;
         var _loc5_;
         var _loc3_;
         if(_level0.inspector.inputText.text == "")
         {
            _loc1_ = _level0;
         }
         else
         {
            _loc15_ = _level0.inspector.inputText.text;
            _loc5_ = _loc15_.split(".");
            _loc1_ = _level0;
            _loc3_ = 0;
            while(_loc3_ < _loc5_.length)
            {
               _loc1_ = _loc1_[_loc5_[_loc3_]];
               _loc3_ = _loc3_ + 1;
            }
         }
         var _loc6_ = "";
         _loc6_ += "<font size=\"8\" color=\"#000000\">";
         _loc6_ += "At: <font color=\"#00bb00\">_level0." + _level0.inspector.inputText.text + "</font>\n";
         if(_level0.inspector.inputText.text != "")
         {
            _loc6_ += "<font color=\"#FF0000\"><a href=\"asfunction:_level0.upLevel,boo\">... (up one level)</a></font>\n";
         }
         _loc6_ += "\n";
         var _loc7_ = "";
         var _loc11_ = "";
         var _loc9_ = "";
         var _loc4_ = "";
         var _loc8_ = "";
         var _loc13_ = "";
         var _loc12_ = "";
         var _loc10_ = "";
         var _loc2_;
         for(var _loc14_ in _loc1_)
         {
            _loc2_ = typeof _loc1_[_loc14_];
            if(_loc2_ == "object")
            {
               if(TextField.prototype.isPrototypeOf(_loc1_[_loc14_]))
               {
                  _loc2_ = "textfield";
               }
               if(Button.prototype.isPrototypeOf(_loc1_[_loc14_]))
               {
                  _loc2_ = "button";
               }
               if(Array.prototype.isPrototypeOf(_loc1_[_loc14_]))
               {
                  _loc2_ = "array";
               }
            }
            switch(_loc2_)
            {
               case "movieclip":
                  _loc7_ += "<a href=\"asfunction:_level0.inspect," + _loc14_ + "\">" + _loc14_ + " : <font color=\"#aa00aa\">" + typeof _loc1_[_loc14_] + "</font></a> [" + _level0.inspector.countChildren(_loc1_,_loc14_) + "] " + String(_loc1_[_loc14_]) + "\n";
                  break;
               case "button":
                  _loc11_ += "<a href=\"asfunction:_level0.inspect," + _loc14_ + "\">" + _loc14_ + " : <font color=\"#777700\">" + "button" + "</font></a> [" + _level0.inspector.countChildren(_loc1_,_loc14_) + "]\n";
                  break;
               case "textfield":
                  _loc9_ += "<a href=\"asfunction:_level0.inspect," + _loc14_ + "\">" + _loc14_ + " : <font color=\"#aa0000\">" + "textfield" + "</font></a> [" + _level0.inspector.countChildren(_loc1_,_loc14_) + "]\n";
                  break;
               case "array":
                  _loc4_ += "<a href=\"asfunction:_level0.inspect," + _loc14_ + "\">" + _loc14_ + " : <font color=\"#00aa66\">" + "array" + "</font></a> [" + _level0.inspector.countChildren(_loc1_,_loc14_) + "]\n";
                  break;
               case "object":
                  _loc4_ += "<a href=\"asfunction:_level0.inspect," + _loc14_ + "\">" + _loc14_ + " : <font color=\"#0000aa\">" + typeof _loc1_[_loc14_] + "</font></a> [" + _level0.inspector.countChildren(_loc1_,_loc14_) + "]\n";
                  break;
               case "string":
                  _loc8_ += _loc14_ + " : " + typeof _loc1_[_loc14_] + " = <font color=\"#006600\">\"" + _level0.inspector.fixString(_loc1_[_loc14_]) + "\"</font>\n";
                  break;
               case "boolean":
                  _loc13_ += _loc14_ + " : " + typeof _loc1_[_loc14_] + " = " + String(_loc1_[_loc14_]) + "\n";
                  break;
               case "number":
                  _loc12_ += _loc14_ + " : " + typeof _loc1_[_loc14_] + " = <font color=\"#004477\">" + String(_loc1_[_loc14_]) + "</font>\n";
                  break;
               default:
                  _loc10_ += _loc14_ + " : " + typeof _loc1_[_loc14_] + "\n";
            }
         }
         _loc6_ += _loc7_ + _loc11_ + _loc9_ + _loc4_ + _loc12_ + _loc13_ + _loc8_ + _loc10_;
         _loc6_ += "</font>";
         _level0.debugs.htmlText = _loc6_;
      };
      this.inputText = this.mc.createTextField("inputText",this.mc.getNextHighestDepth(),0,0,200,40);
      this.inputText.type = "input";
      this.inputText.border = true;
   }
   function debug(str)
   {
      _level0.debug(str);
   }
   function onKeyDown()
   {
      if(!this.common.getDev())
      {
         return undefined;
      }
      if((Key.getCode() == 34 || Key.getCode() == 122) && Key.isDown(16))
      {
         _level0.inspector.hits.onPress();
      }
   }
   function fixString(str)
   {
      var _loc2_ = "";
      var _loc1_ = 0;
      while(_loc1_ < str.length)
      {
         switch(str.charAt(_loc1_))
         {
            case "<":
               _loc2_ += "&lt;";
               break;
            case ">":
               _loc2_ += "&gt;";
               break;
            default:
               _loc2_ += str.charAt(_loc1_);
         }
         _loc1_ = _loc1_ + 1;
      }
      return _loc2_;
   }
   function countChildren(ob, str)
   {
      var _loc1_ = 0;
      for(var _loc4_ in ob[str])
      {
         _loc1_ += 1;
      }
      return String(_loc1_);
   }
   function upLevel(toss)
   {
      var _loc4_ = _level0.inspector.inputText.text;
      var _loc3_ = _loc4_.split(".");
      var _loc2_ = "";
      var _loc1_ = 0;
      while(_loc1_ < _loc3_.length - 1)
      {
         if(_loc1_ > 0)
         {
            _loc2_ += ".";
         }
         _loc2_ += _loc3_[_loc1_];
         _loc1_ = _loc1_ + 1;
      }
      _level0.inspector.inputText.text = _loc2_;
      _level0.inspector.hits.onPress();
   }
   function inspect(str)
   {
      if(_level0.inspector.inputText.text == "")
      {
         _level0.inspector.inputText.text = str;
      }
      else
      {
         _level0.inspector.inputText.text += "." + str;
      }
      _level0.inspector.hits.onPress();
   }
}
