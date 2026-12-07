class Internationalizer
{
   var simStrings;
   function Internationalizer(simStrings)
   {
      this.simStrings = simStrings;
      this.initialize();
   }
   function initialize()
   {
      this.setString(_level0.GUIPanel_mc.height_mc.label_txt,"altitude","center");
      this.setString(_level0.GUIPanel_mc.range_mc.label_txt,"range","center");
      this.setString(_level0.GUIPanel_mc.vX_mc.label_txt,"vX","center");
      this.setString(_level0.GUIPanel_mc.vY_mc.label_txt,"vY","center");
      this.setString(_level0.GUIPanel_mc.thrust_mc.label_txt,"thrust","center");
      this.setString(_level0.GUIPanel_mc.fuelGauge_mc.label_txt,"fuel","center");
      this.setString(_level0.GUIPanel_mc.fuelGauge_mc.f_txt,"full","right");
      this.setString(_level0.GUIPanel_mc.fuelGauge_mc.e_txt,"empty","right");
      this.setString(_level0.moreGUI_mc.sound_ch.label_txt,"sound","left");
      this.setString(_level0.moreGUI_mc.vectors_ch.label_txt,"vectors","left");
      this.setString(_level0.view2_mc.scoreReadout_mc.label_txt,"score","right");
      this.setString(_root.view2_mc.resetButton_mc.label_txt,"reset","center");
      _root.view2_mc.helpButton_mc.buttonLabel1 = this.simStrings["get"]("help");
      _root.view2_mc.helpButton_mc.buttonLabel2 = this.simStrings["get"]("unpause");
      _root.view2_mc.helpButton_mc.gotoAndPlay(2);
      _root.view2_mc.helpButton_mc.gotoAndStop(1);
      this.setString(_root.introPlaque_mc.label1_txt,"label1","left");
      this.setString(_root.introPlaque_mc.label2_txt,"label2","right");
      this.setString(_root.introPlaque_mc.label3_txt,"label3","right");
      this.setString(_root.introPlaque_mc.label4_txt,"label4","right");
      this.setString(_root.introPlaque_mc.label5_txt,"label5","left");
      this.setString(_root.introPlaque_mc.label6_txt,"label6","center");
      this.setString(_root.introPlaque_mc.label7_txt,"label7","left");
      this.setString(_root.introPlaque_mc.startButton_mc.label_txt,"start","center");
      this.setString(_root.view2_mc.pausedSign_mc.label_txt,"paused","center");
      this.setString(_level0.landingSpeedReport_mc.label1_txt,"softLandingsColon","right");
      this.setString(_level0.landingSpeedReport_mc.label2_txt,"hardLandingsColon","right");
      _root.landingSpeed_str = this.simStrings["get"]("landingSpeedEq");
      _root.softLanding_str = this.simStrings["get"]("softLanding");
      _root.hardLanding_str = this.simStrings["get"]("hardLanding");
      _root.crashDamaged_str = this.simStrings["get"]("crash1");
      _root.crashKilled_str = this.simStrings["get"]("crash2");
      this.setString(_root.boulderCrashReport_mc.label_txt,"hitBoulder","center");
      this.setString(_level0.helpPlaque_mc.help1_txt,"help1","left");
      this.setString(_level0.helpPlaque_mc.help2_txt,"help2","center");
      this.setString(_level0.helpPlaque_mc.help3_txt,"help3","center");
      this.setString(_level0.helpPlaque_mc.r_txt,"r","center");
      this.setString(_level0.helpPlaque_mc.p_txt,"p","center");
      this.setString(_root.helpPlaque_mc.label2_txt,"label2","right");
      this.setString(_root.helpPlaque_mc.label3_txt,"label3","right");
      this.setString(_root.helpPlaque_mc.label4_txt,"label4","right");
      this.setString(_root.helpPlaque_mc.label5_txt,"label5","left");
      this.setString(_root.helpPlaque_mc.label6_txt,"label6","center");
      this.setString(_level0.helpPlaque_mc.velVector_txt,"velVector","left");
      this.setString(_level0.helpPlaque_mc.accVector_txt,"accVector","left");
      this.setString(_level0.helpPlaque_mc.longHelp_txt,"longHelp","left");
   }
   function setString(field, key, alignment)
   {
      var _loc5_ = this.simStrings["get"](key);
      var _loc7_ = field.getTextFormat();
      var _loc3_;
      var _loc4_;
      var _loc2_;
      if(!(_loc5_ == "keyNotFound" || _loc5_ == ""))
      {
         if(field.html)
         {
            field.htmlText = _loc5_;
         }
         else
         {
            _loc3_ = _loc5_.split("\\n");
            if(_loc3_.length > 1)
            {
               _loc4_ = "";
               _loc2_ = 0;
               while(_loc2_ < _loc3_.length)
               {
                  _loc4_ += _loc3_[_loc2_] + "\n";
                  _loc2_ = _loc2_ + 1;
               }
               _loc5_ = _loc4_;
            }
            field.text = _loc5_;
         }
         _level0.common.prepareTranslatedTextField(field);
         this.resizeText(field,alignment);
      }
   }
   function setComponentLabel(myComponent, key)
   {
      var _loc2_ = this.simStrings["get"](key);
      if(!(_loc2_ == "keyNotFound" || _loc2_ == ""))
      {
         myComponent.label = _loc2_;
      }
   }
   function setListComponentLabel(myComponent, itemNbr, key)
   {
      var _loc2_ = this.simStrings["get"](key);
      if(!(_loc2_ == "keyNotFound" || _loc2_ == ""))
      {
         myComponent.replaceItemAt(itemNbr,_loc2_);
      }
   }
   function coverStaticString(field, key, alignment)
   {
      var _loc5_ = this.simStrings["get"](key);
      var _loc3_;
      var _loc4_;
      var _loc2_;
      if(!(_loc5_ == "keyNotFound" || _loc5_ == ""))
      {
         if(field.html)
         {
            field.htmlText = _loc5_;
         }
         else
         {
            _loc3_ = _loc5_.split("\\n");
            if(_loc3_.length > 1)
            {
               _loc4_ = "";
               _loc2_ = 0;
               while(_loc2_ < _loc3_.length)
               {
                  _loc4_ += _loc3_[_loc2_] + "\n";
                  _loc2_ = _loc2_ + 1;
               }
               _loc5_ = _loc4_;
            }
            field.background = true;
            field.backgroundColor = 16777062;
            field.text = _loc5_;
            trace("static cover text: " + field.text);
         }
         this.resizeText(field,alignment);
      }
   }
   function resizeText(txtField, alignment)
   {
      var _loc1_ = txtField;
      var _loc2_ = txtField.getTextFormat();
      alignment;
      var _loc3_;
      var _loc4_;
      var _loc6_;
      if(_loc1_.textWidth + 2 >= _loc1_._width)
      {
         trace("name: " + _loc1_._name + "  text resized ");
         _loc3_ = 1.15 * _loc1_.textWidth / _loc1_._width;
         _loc4_ = _loc1_._height;
         trace(_loc1_.text + " too long by factor of " + _loc3_ + "   Initial height is " + _loc1_._height + "   Initial y is " + _loc1_._y);
         _loc2_.size = Math.round(_loc2_.size / _loc3_);
         _loc1_.setTextFormat(_loc2_);
         trace("New font size is " + _loc1_.getTextFormat().size);
         _loc1_.autoSize = alignment;
         _loc6_ = _loc1_._height;
         _loc1_._y += (_loc4_ - _loc6_) / 2;
      }
   }
}
