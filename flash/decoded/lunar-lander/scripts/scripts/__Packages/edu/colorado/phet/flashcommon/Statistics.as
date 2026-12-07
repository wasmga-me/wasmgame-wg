class edu.colorado.phet.flashcommon.Statistics
{
   var common;
   var messageError;
   function Statistics()
   {
      this.messageError = false;
      this.common = _level0.common;
      _level0.statistics = this;
      this.common.statistics = this;
   }
   function debug(str)
   {
      _level0.debug(str);
   }
   function fieldTranslate(field)
   {
      var _loc4_ = this.common.strings["get"]("StatisticsField-" + field,field);
      if(_loc4_ != field)
      {
         return _loc4_;
      }
      this.debug("WARNING Statistics: could not translate " + field + "\n");
      var _loc3_ = {message_type:"Message type",message_version:"Message version",sim_type:"Simulation type",sim_project:"Project name",sim_name:"Simulation name",sim_major_version:"Simulation version (major)",sim_minor_version:"Simulation version (minor)",sim_dev_version:"Simulation version (dev)",sim_revision:"Simulation version (revision)",sim_version_timestamp:"Simulation version (timestamp)",sim_distribution_tag:"Simulation version (distribution)",sim_locale_language:"Language",sim_locale_country:"Country",sim_deployment:"Deployment type",sim_dev:"Is this a developer version?",sim_total_sessions:"Total number of times this simulation has been run",sim_sessions_since:"Number of times this simulation has been run since last online",host_flash_os:"Operating system and name",host_flash_version:"Flash Player version",host_locale_language:"Host language",host_flash_time_offset:"Timezone",host_flash_accessibility:"Using an accessible device?",host_flash_domain:"Simulation domain",user_preference_file_creation_time:"Preferences file creation time",user_total_sessions:"Total number of times all simulations have been run",user_installation_timestamp:"PhET installation timestamp"};
      if(_loc3_[field] != undefined)
      {
         return _loc3_[field];
      }
      this.debug("WARNING Statistics: could not find default for " + field + "\n");
      return field;
   }
   function fieldFormat(field, val, humanReadable)
   {
      if(humanReadable)
      {
         return this.fieldTranslate(field) + " " + unescape(this.messageEscape(val) + "\n");
      }
      return field + " = \'" + this.messageEscape(val) + "\' \n";
   }
   function sessionStartMessage(humanReadable)
   {
      var _loc2_ = "";
      this.common.preferences.load();
      _loc2_ += this.fieldFormat("message_type","session",humanReadable);
      _loc2_ += this.fieldFormat("message_version","0",humanReadable);
      _loc2_ += this.fieldFormat("sim_type","flash",humanReadable);
      _loc2_ += this.fieldFormat("sim_project",this.common.getSimProject(),humanReadable);
      _loc2_ += this.fieldFormat("sim_name",this.common.getSimName(),humanReadable);
      _loc2_ += this.fieldFormat("sim_major_version",this.common.getVersionMajor(),humanReadable);
      _loc2_ += this.fieldFormat("sim_minor_version",this.common.getVersionMinor(),humanReadable);
      _loc2_ += this.fieldFormat("sim_dev_version",this.common.getVersionDev(),humanReadable);
      _loc2_ += this.fieldFormat("sim_revision",this.common.getVersionRevision(),humanReadable);
      _loc2_ += this.fieldFormat("sim_version_timestamp",this.common.getVersionTimestamp(),humanReadable);
      _loc2_ += this.fieldFormat("sim_locale_language",this.common.getLanguage(),humanReadable);
      _loc2_ += this.fieldFormat("sim_locale_country",this.common.getCountry(),humanReadable);
      _loc2_ += this.fieldFormat("sim_sessions_since",this.common.preferences.visitsSince(),humanReadable);
      _loc2_ += this.fieldFormat("sim_total_sessions",this.common.preferences.visitsEver(),humanReadable);
      _loc2_ += this.fieldFormat("sim_deployment",this.common.getDeployment(),humanReadable);
      _loc2_ += this.fieldFormat("sim_distribution_tag",this.common.getDistributionTag(),humanReadable);
      _loc2_ += this.fieldFormat("sim_dev",String(this.common.getDev()),humanReadable);
      _loc2_ += this.fieldFormat("host_flash_os",System.capabilities.os,humanReadable);
      _loc2_ += this.fieldFormat("host_flash_version",System.capabilities.version,humanReadable);
      _loc2_ += this.fieldFormat("host_locale_language",System.capabilities.language,humanReadable);
      _loc2_ += this.fieldFormat("host_flash_time_offset",String(new Date().getTimezoneOffset()),humanReadable);
      _loc2_ += this.fieldFormat("host_flash_accessibility",String(System.capabilities.hasAccessibility),humanReadable);
      _loc2_ += this.fieldFormat("host_flash_domain",new LocalConnection().domain(),humanReadable);
      _loc2_ += this.fieldFormat("user_preference_file_creation_time",this.common.preferences.getUserTime(),humanReadable);
      _loc2_ += this.fieldFormat("user_installation_timestamp",this.common.getInstallationTimestamp(),humanReadable);
      _loc2_ += this.fieldFormat("user_total_sessions",this.common.preferences.getUserTotalSessions(),humanReadable);
      this.common.preferences.unload();
      return _loc2_;
   }
   function sendSessionStart()
   {
      this.common.preferences.load();
      if(!this.common.preferences.areStatisticsMessagesAllowed())
      {
         this.debug("Statistics: cannot send session start message: statistics messages disabled\n");
         this.common.preferences.unload();
         return undefined;
      }
      if(!this.common.preferences.isPrivacyOK())
      {
         this.debug("Statistics: cannot send session start message: have not accepted agreement yet\n");
         this.common.preferences.unload();
         return undefined;
      }
      if(!this.common.hasFlashVars())
      {
         this.debug("Statistics: flash vars were not detected, will not send message\n");
         this.common.preferences.unload();
         return undefined;
      }
      this.common.preferences.unload();
      this.debug("Statistics: sending session start message\n");
      var _loc3_ = "<?xml version=\"1.0\"?><submit_message><statistics_message " + this.sessionStartMessage(false) + " /></submit_message>";
      var _loc2_ = new XML(_loc3_);
      _loc2_.addRequestHeader("Content-type","text/xml");
      this.sendXML(_loc2_);
   }
   function sendXML(xml)
   {
      if(this.messageError)
      {
         return undefined;
      }
      xml.contentType = "text/xml";
      var reply = new XML();
      _level0.statisticsReply = reply;
      reply.ignoreWhite = true;
      reply.onLoad = function(success)
      {
         var _loc3_;
         var _loc5_;
         var _loc2_;
         var _loc1_;
         if(success)
         {
            _level0.debug("Statistics: message received:\n");
            _level0.debug(reply.toString() + "\n");
            _loc3_ = false;
            _loc5_ = reply.childNodes[0];
            if(_loc5_.attributes.success == "true")
            {
               _loc2_ = _loc5_.childNodes;
               for(var _loc4_ in _loc2_)
               {
                  _loc1_ = _loc2_[_loc4_];
                  if(_loc1_.nodeName == "statistics_message_response")
                  {
                     if(_loc1_.attributes.success == "true")
                     {
                        _level0.debug("Statistics: statistics_message_response found\n");
                        _loc3_ = true;
                     }
                     else
                     {
                        _level0.debug("Statistics: statistics_message_response FAILURE\n");
                     }
                  }
               }
            }
            else
            {
               _level0.debug("Statistics: phet_info_response FAILURE\n");
            }
            if(_loc3_)
            {
               _level0.debug("Statistics: Message Handshake Successful\n");
               _level0.common.preferences.resetSince();
            }
            else
            {
               _level0.debug("WARNING: Statistics: Message Handshake Failure\n");
            }
         }
         else
         {
            _level0.debug("Statistics: message error!\n");
         }
      };
      xml.sendAndLoad("http://" + edu.colorado.phet.flashcommon.FlashCommon.getMainServer() + "/statistics/submit_message.php",reply);
   }
   function messageEscape(val)
   {
      var _loc3_;
      if(typeof val == "string")
      {
         _loc3_ = val;
      }
      else if(typeof val == "number")
      {
         _loc3_ = String(val);
      }
      else
      {
         if(typeof val == "null")
         {
            return edu.colorado.phet.flashcommon.FlashCommon.NULLVAL;
         }
         this.debug("WARNING: Statistics.messageEscape invalid type: " + typeof val + " = " + String(val) + "\n");
         _loc3_ = String(val);
      }
      if(_loc3_ == null || _loc3_ == undefined || this.common.isPlaceholder(_loc3_))
      {
         return edu.colorado.phet.flashcommon.FlashCommon.NULLVAL;
      }
      return escape(_loc3_);
   }
}
